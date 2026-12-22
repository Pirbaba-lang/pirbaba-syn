//! syn-oracle: canonical dump (spec v1) of a Rust source file, using
//! real syn 3.0.10. The pirbaba-syn side (tools/dump) emits the same
//! format; scripts/diff_compare.sh diffs the two byte for byte.
//! See docs/DIFF.md for the spec summary and normalizations.
//!
//! Child order per node follows syn struct field order (attrs first,
//! then generics, then kind-specific children in field order), except
//! where the spec names a wrapper (TYPE/INIT/TARGET/SELF/TRAIT/START/
//! END/ELSE/GUARD, LEN, OUTPUT, REST, DISCR, GAT, PREDTEXT, FOR).
//! Where pirbaba-syn has no accessor for a piece (predicate bound
//! text, GAT generics, member flags/attrs/structured inputs, qself
//! position on expr/pat, method turbofish args), this side encodes
//! the same lossy form the Pirbaba dump can emit; docs/DIFF.md
//! lists every such normalization.
//!
//! Usage: syn-oracle <file.rs>
//! Exit 0 even on tokenize/parse error (the dump encodes the error);
//! exit 2 on usage/IO error.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::ToTokens;
use std::fmt::Write as _;
use std::process::exit;
use std::str::FromStr;
use syn::*;

// ---------- output sink ----------

struct Out {
    buf: String,
}

impl Out {
    fn line(&mut self, depth: usize, text: &str) {
        for _ in 0..depth {
            self.buf.push_str("  ");
        }
        self.buf.push_str(text);
        self.buf.push('\n');
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{:02x}", b);
    }
    s
}

fn b01(b: bool) -> u8 {
    if b {
        1
    } else {
        0
    }
}

fn vis_name(vis: &Visibility) -> &'static str {
    match vis {
        Visibility::Public(_) => "public",
        Visibility::Restricted(_) => "restricted",
        Visibility::Inherited => "inherited",
    }
}

/// Flags in fixed spec order; "-" when empty.
fn flags_str(flags: &[&str]) -> String {
    const ORDER: &[&str] = &[
        "const", "async", "unsafe", "extern", "mut", "negative", "unit", "tuple", "named",
        "inline", "default",
    ];
    let picked: Vec<&str> = ORDER.iter().copied().filter(|f| flags.contains(f)).collect();
    if picked.is_empty() {
        "-".to_string()
    } else {
        picked.join(",")
    }
}

fn safety_unsafe(safety: &Safety) -> bool {
    matches!(safety, Safety::Unsafe(_))
}

fn member_name(member: &Member) -> String {
    match member {
        Member::Named(ident) => ident.to_string(),
        Member::Unnamed(index) => index.index.to_string(),
    }
}

fn delim_name(d: &MacroDelimiter) -> &'static str {
    match d {
        MacroDelimiter::Paren(_) => "paren",
        MacroDelimiter::Brace(_) => "brace",
        MacroDelimiter::Bracket(_) => "bracket",
    }
}

// ---------- token lines ----------

/// If `trees[i..]` is a doc-comment attribute pattern
/// (`# [doc = "..."]` outer, `# ! [doc = "..."]` inner), return
/// (inner, trimmed value, trees consumed). proc-macro2 does not
/// produce doc comments as tokens; rustc-style source tokenized via
/// TokenStream::from_str keeps `///` as... nothing? In practice
/// proc-macro2 drops comments, so doc comments in the TOKENS section
/// only appear when the source literally contains #[doc = "..."].
/// The Pirbaba tokenizer produces DOC tokens for /// and //!; the
/// pattern detection here makes literal #[doc] match that shape.
fn doc_pattern(trees: &[TokenTree], i: usize) -> Option<(bool, String, usize)> {
    let is_punct = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(p) if p.as_char() == c);
    if !is_punct(trees.get(i)?, '#') {
        return None;
    }
    let mut j = i + 1;
    let mut inner = false;
    if trees.get(j).map_or(false, |t| is_punct(t, '!')) {
        inner = true;
        j += 1;
    }
    let group = match trees.get(j)? {
        TokenTree::Group(g) if g.delimiter() == Delimiter::Bracket => g,
        _ => return None,
    };
    let inner_trees: Vec<TokenTree> = group.stream().into_iter().collect();
    if inner_trees.len() != 3 {
        return None;
    }
    match (&inner_trees[0], &inner_trees[1], &inner_trees[2]) {
        (TokenTree::Ident(id), TokenTree::Punct(eq), TokenTree::Literal(lit))
            if id == "doc" && eq.as_char() == '=' =>
        {
            // Value must be a string literal; reuse syn's unescaping.
            let lit_str: LitStr = syn::parse_str(&lit.to_string()).ok()?;
            let value = lit_str.value();
            let trimmed = value.trim_matches(|c| c == ' ' || c == '\t').to_string();
            Some((inner, trimmed, j - i + 1))
        }
        _ => None,
    }
}

fn dump_tokens(out: &mut Out, depth: usize, stream: &TokenStream) {
    let trees: Vec<TokenTree> = stream.clone().into_iter().collect();
    dump_token_trees(out, depth, &trees);
}

fn dump_token_trees(out: &mut Out, depth: usize, trees: &[TokenTree]) {
    let mut i = 0;
    while i < trees.len() {
        if let Some((inner, value, consumed)) = doc_pattern(trees, i) {
            out.line(
                depth,
                &format!("D {} {}", b01(inner), hex(value.as_bytes())),
            );
            i += consumed;
            continue;
        }
        match &trees[i] {
            TokenTree::Ident(ident) => {
                out.line(depth, &format!("I {}", ident));
                i += 1;
            }
            TokenTree::Punct(p) => {
                // Lifetime: '\'' Joint followed by Ident merges to L.
                if p.as_char() == '\''
                    && p.spacing() == proc_macro2::Spacing::Joint
                    && matches!(trees.get(i + 1), Some(TokenTree::Ident(_)))
                {
                    if let Some(TokenTree::Ident(ident)) = trees.get(i + 1) {
                        out.line(depth, &format!("L '{}", ident));
                        i += 2;
                        continue;
                    }
                }
                out.line(depth, &format!("P {}", p.as_char()));
                i += 1;
            }
            TokenTree::Literal(lit) => {
                out.line(depth, &format!("T {}", lit));
                i += 1;
            }
            TokenTree::Group(group) => {
                let name = match group.delimiter() {
                    Delimiter::Parenthesis => "paren",
                    Delimiter::Bracket => "bracket",
                    Delimiter::Brace => "brace",
                    Delimiter::None => "none",
                };
                out.line(depth, &format!("G {}", name));
                dump_tokens(out, depth + 1, &group.stream());
                out.line(depth, "/G");
                i += 1;
            }
        }
    }
}

/// Bound dump, uniform everywhere: `BOUND` + token lines of the
/// canonical (quote) bound tokens. Pirbaba side retokenizes its
/// canonical bound_text.
fn dump_bound_tokens(out: &mut Out, depth: usize, stream: TokenStream) {
    out.line(depth, "BOUND");
    dump_tokens(out, depth + 1, &stream);
}

fn dump_bound(out: &mut Out, depth: usize, bound: &TypeParamBound) {
    dump_bound_tokens(out, depth, bound.to_token_stream());
}

fn dump_bounds(out: &mut Out, depth: usize, bounds: &punctuated::Punctuated<TypeParamBound, Token![+]>) {
    for bound in bounds {
        dump_bound(out, depth, bound);
    }
}

// ---------- attributes ----------

fn path_canonical(path: &Path) -> String {
    let mut s = String::new();
    if path.leading_colon.is_some() {
        s.push_str("::");
    }
    let segs: Vec<String> = path.segments.iter().map(|seg| seg.ident.to_string()).collect();
    s.push_str(&segs.join("::"));
    s
}

fn dump_attr(out: &mut Out, depth: usize, attr: &Attribute) {
    // AttrStyle (inner/outer) is not dumped (spec); file attrs are
    // inner, item/member attrs outer, by position.
    let (kind, path) = match &attr.meta {
        Meta::Path(p) => ("Path", p),
        Meta::List(l) => ("List", &l.path),
        Meta::NameValue(nv) => ("NameValue", &nv.path),
    };
    out.line(depth, &format!("ATTR {} {}", path_canonical(path), kind));
    match &attr.meta {
        Meta::Path(_) => {}
        Meta::List(list) => {
            // Delimiter not dumped (spec); token lines only.
            dump_tokens(out, depth + 1, &list.tokens);
        }
        Meta::NameValue(nv) => {
            if path_canonical(path) == "doc" {
                if let Expr::Lit(ExprLit {
                    lit: Lit::Str(s), ..
                }) = &nv.value
                {
                    let value = s.value();
                    let trimmed = value.trim_matches(|c| c == ' ' || c == '\t');
                    out.line(depth + 1, &format!("DOCVAL {}", hex(trimmed.as_bytes())));
                    return;
                }
            }
            dump_expr(out, depth + 1, &nv.value);
        }
    }
}

fn dump_attrs(out: &mut Out, depth: usize, attrs: &[Attribute]) {
    for attr in attrs {
        dump_attr(out, depth, attr);
    }
}

// ---------- generics ----------

/// `FOR` + token lines of the whole `for<...>` binder. The
/// Pirbaba side has no lifetimes accessor on SynType/closure, so
/// it retokenizes the printed `for<...>` prefix; quote tokens of
/// BoundLifetimes are the same token sequence.
fn dump_for(out: &mut Out, depth: usize, lifetimes: &BoundLifetimes) {
    out.line(depth, "FOR");
    dump_tokens(out, depth + 1, &lifetimes.to_token_stream());
}

fn dump_generics(out: &mut Out, depth: usize, generics: &Generics) {
    let has_where = generics
        .where_clause
        .as_ref()
        .map_or(false, |w| !w.predicates.is_empty());
    if generics.params.is_empty() && !has_where {
        return;
    }
    out.line(depth, "GENERICS");
    for param in &generics.params {
        match param {
            GenericParam::Lifetime(p) => {
                out.line(depth + 1, &format!("PARAM lifetime '{}", p.lifetime.ident));
                for bound in &p.bounds {
                    dump_bound_tokens(out, depth + 2, bound.to_token_stream());
                }
            }
            GenericParam::Type(p) => {
                out.line(depth + 1, &format!("PARAM type {}", p.ident));
                dump_bounds(out, depth + 2, &p.bounds);
                if let Some((_, default)) = &p.default {
                    out.line(depth + 2, "DEFAULT");
                    dump_type(out, depth + 3, default);
                }
            }
            GenericParam::Const(p) => {
                out.line(depth + 1, &format!("PARAM const {}", p.ident));
                out.line(depth + 2, "TYPE");
                dump_type(out, depth + 3, &p.ty);
                if let Some((_, default)) = &p.default {
                    out.line(depth + 2, "DEFAULT");
                    dump_expr(out, depth + 3, default);
                }
            }
        }
    }
    if let Some(where_clause) = &generics.where_clause {
        if !where_clause.predicates.is_empty() {
            out.line(depth + 1, "WHERE");
            for pred in &where_clause.predicates {
                match pred {
                    // pirbaba-syn has no predicate bound-text
                    // accessor (and the for<> binder only rides
                    // in the printed predicate), so PREDTEXT
                    // carries the whole predicate as tokens on
                    // both sides. Predicate attrs are stripped:
                    // counted-not-kept on the Pirbaba side.
                    WherePredicate::Type(p) => {
                        out.line(depth + 2, "PRED type");
                        dump_type(out, depth + 3, &p.bounded_ty);
                        out.line(depth + 3, "PREDTEXT");
                        let mut pred = p.clone();
                        pred.attrs.clear();
                        dump_tokens(out, depth + 4, &pred.to_token_stream());
                    }
                    WherePredicate::Lifetime(p) => {
                        out.line(
                            depth + 2,
                            &format!("PRED lifetime '{}", p.lifetime.ident),
                        );
                        out.line(depth + 3, "PREDTEXT");
                        let mut pred = p.clone();
                        pred.attrs.clear();
                        dump_tokens(out, depth + 4, &pred.to_token_stream());
                    }
                    // syn 3.0.10 WherePredicate has no Verbatim variant.
                    _ => {
                        out.line(depth + 2, "PRED verbatim");
                        dump_tokens(out, depth + 3, &pred.to_token_stream());
                    }
                }
            }
        }
    }
}

// ---------- paths ----------

fn dump_qself(out: &mut Out, depth: usize, qself: &QSelf) {
    out.line(depth, &format!("QSELF pos={}", qself.position));
    dump_type(out, depth + 1, &qself.ty);
}

/// Expr/pat qself: pirbaba-syn keeps only a HAS_QSELF flag (no
/// position/type accessor), except Expr::Path, which keeps the
/// qself type node and dumps its printed form as tokens. Encode
/// exactly that: `QSELF pos=-1`, plus qself-type token lines for
/// Expr::Path only. Type::Path qself stays exact (dump_qself).
fn dump_qself_expr_path(out: &mut Out, depth: usize, qself: &QSelf) {
    out.line(depth, "QSELF pos=-1");
    dump_tokens(out, depth + 1, &qself.ty.to_token_stream());
}

fn dump_qself_flag_only(out: &mut Out, depth: usize) {
    out.line(depth, "QSELF pos=-1");
}

fn dump_angle_args(
    out: &mut Out,
    depth: usize,
    args: &AngleBracketedGenericArguments,
) {
    for arg in &args.args {
        match arg {
            GenericArgument::Lifetime(lt) => {
                out.line(depth, &format!("ARG lifetime '{}", lt.ident));
            }
            GenericArgument::Type(ty) => {
                out.line(depth, "ARG type");
                dump_type(out, depth + 1, ty);
            }
            GenericArgument::Const(expr) => {
                out.line(depth, "ARG const");
                dump_expr(out, depth + 1, expr);
            }
            // GAT generics (Item<'a> = ...) have no accessor on
            // the Pirbaba side; it dumps the whole argument's
            // canonical text as tokens under GAT, then the
            // structured value/bounds. Same here.
            GenericArgument::AssocType(at) => {
                out.line(depth, &format!("ARG assoctype {}", at.ident));
                if at.generics.is_some() {
                    out.line(depth + 1, "GAT");
                    dump_tokens(out, depth + 2, &arg.to_token_stream());
                }
                dump_type(out, depth + 1, &at.ty);
            }
            GenericArgument::AssocConst(ac) => {
                out.line(depth, &format!("ARG assocconst {}", ac.ident));
                if ac.generics.is_some() {
                    out.line(depth + 1, "GAT");
                    dump_tokens(out, depth + 2, &arg.to_token_stream());
                }
                dump_expr(out, depth + 1, &ac.value);
            }
            GenericArgument::Constraint(c) => {
                out.line(depth, &format!("ARG constraint {}", c.ident));
                if c.generics.is_some() {
                    out.line(depth + 1, "GAT");
                    dump_tokens(out, depth + 2, &arg.to_token_stream());
                }
                dump_bounds(out, depth + 1, &c.bounds);
            }
            _ => {
                out.line(depth, "ARG verbatim");
                dump_tokens(out, depth + 1, &arg.to_token_stream());
            }
        }
    }
}

fn dump_path(out: &mut Out, depth: usize, path: &Path) {
    out.line(
        depth,
        &format!("PATH leading={}", b01(path.leading_colon.is_some())),
    );
    for seg in &path.segments {
        let (args_name, turbofish) = match &seg.arguments {
            PathArguments::None => ("none", false),
            PathArguments::AngleBracketed(a) => ("angle", a.colon2_token.is_some()),
            PathArguments::Parenthesized(_) => ("paren", false),
        };
        out.line(
            depth + 1,
            &format!(
                "SEG {} args={} turbofish={}",
                seg.ident,
                args_name,
                b01(turbofish)
            ),
        );
        match &seg.arguments {
            PathArguments::None => {}
            PathArguments::AngleBracketed(a) => dump_angle_args(out, depth + 2, a),
            PathArguments::Parenthesized(p) => {
                // Input names have no accessor on the Pirbaba
                // side (arg_type only): INPUT + type tree.
                for input in &p.inputs {
                    out.line(depth + 2, "INPUT");
                    dump_type(out, depth + 3, &input.ty);
                }
                if let ReturnType::Type(_, ty) = &p.output {
                    out.line(depth + 2, "OUTPUT");
                    dump_type(out, depth + 3, ty);
                }
            }
        }
    }
}

fn dump_macro(out: &mut Out, depth: usize, mac: &Macro) {
    out.line(depth, &format!("MACRO {}", delim_name(&mac.delimiter)));
    dump_tokens(out, depth + 1, &mac.tokens);
}

// ---------- types ----------

fn dump_type(out: &mut Out, depth: usize, ty: &Type) {
    match ty {
        Type::Array(t) => {
            out.line(depth, "TYPE Array");
            dump_type(out, depth + 1, &t.elem);
            out.line(depth + 1, "LEN");
            dump_expr(out, depth + 2, &t.len);
        }
        Type::FnPtr(t) => {
            out.line(depth, "TYPE FnPtr");
            let extern_abi = match &t.abi {
                Some(abi) => match &abi.name {
                    Some(name) => hex(name.value().as_bytes()),
                    None => "-".to_string(),
                },
                None => "-".to_string(),
            };
            out.line(
                depth + 1,
                &format!(
                    "FLAGS unsafe={} extern={} abi={} variadic={}",
                    b01(t.unsafety.is_some()),
                    b01(t.abi.is_some()),
                    extern_abi,
                    b01(t.variadic.is_some())
                ),
            );
            if let Some(lifetimes) = &t.lifetimes {
                dump_for(out, depth + 1, lifetimes);
            }
            for input in &t.inputs {
                let name = match &input.name {
                    Some((ident, _)) => ident.to_string(),
                    None => "-".to_string(),
                };
                out.line(depth + 1, &format!("INPUT {}", name));
                dump_type(out, depth + 2, &input.ty);
            }
            if let ReturnType::Type(_, output) = &t.output {
                out.line(depth + 1, "OUTPUT");
                dump_type(out, depth + 2, output);
            }
        }
        Type::Group(t) => {
            out.line(depth, "TYPE Group");
            dump_type(out, depth + 1, &t.elem);
        }
        Type::ImplTrait(t) => {
            out.line(depth, "TYPE ImplTrait");
            out.line(depth + 1, "FLAGS dyn=0");
            dump_bounds(out, depth + 1, &t.bounds);
        }
        Type::Infer(_) => out.line(depth, "TYPE Infer"),
        Type::Macro(t) => {
            out.line(depth, "TYPE Macro");
            dump_path(out, depth + 1, &t.mac.path);
            dump_macro(out, depth + 1, &t.mac);
        }
        Type::Never(_) => out.line(depth, "TYPE Never"),
        Type::Paren(t) => {
            out.line(depth, "TYPE Paren");
            dump_type(out, depth + 1, &t.elem);
        }
        Type::Path(t) => {
            out.line(depth, "TYPE Path");
            if let Some(qself) = &t.qself {
                dump_qself(out, depth + 1, qself);
            }
            dump_path(out, depth + 1, &t.path);
        }
        Type::Ptr(t) => {
            out.line(depth, "TYPE Ptr");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS mut={}",
                    b01(matches!(t.mutability, PointerMutability::Mut(_)))
                ),
            );
            dump_type(out, depth + 1, &t.elem);
        }
        Type::Reference(t) => {
            out.line(depth, "TYPE Reference");
            let lifetime = match &t.lifetime {
                Some(lt) => format!("'{}", lt.ident),
                None => "-".to_string(),
            };
            out.line(
                depth + 1,
                &format!(
                    "FLAGS mut={} lifetime={}",
                    b01(t.mutability.is_some()),
                    lifetime
                ),
            );
            dump_type(out, depth + 1, &t.elem);
        }
        Type::Slice(t) => {
            out.line(depth, "TYPE Slice");
            dump_type(out, depth + 1, &t.elem);
        }
        Type::TraitObject(t) => {
            out.line(depth, "TYPE TraitObject");
            out.line(
                depth + 1,
                &format!("FLAGS dyn={}", b01(t.dyn_token.is_some())),
            );
            dump_bounds(out, depth + 1, &t.bounds);
        }
        Type::Tuple(t) => {
            out.line(depth, "TYPE Tuple");
            for elem in &t.elems {
                dump_type(out, depth + 1, elem);
            }
        }
        Type::Verbatim(tokens) => {
            out.line(depth, "TYPE Verbatim");
            dump_tokens(out, depth + 1, tokens);
        }
        _ => {
            out.line(depth, "TYPE Verbatim");
            dump_tokens(out, depth + 1, &ty.to_token_stream());
        }
    }
}

// ---------- literals ----------

fn suffix_or_dash(suffix: &str) -> &str {
    if suffix.is_empty() {
        "-"
    } else {
        suffix
    }
}

fn dump_lit(out: &mut Out, depth: usize, lit: &Lit) {
    let line = match lit {
        Lit::Str(s) => format!(
            "LIT Str suffix={} value={}",
            suffix_or_dash(s.suffix()),
            hex(s.value().as_bytes())
        ),
        Lit::ByteStr(s) => format!(
            "LIT ByteStr suffix={} value={}",
            suffix_or_dash(s.suffix()),
            hex(&s.value())
        ),
        Lit::CStr(s) => format!(
            "LIT CStr suffix={} value={}",
            suffix_or_dash(s.suffix()),
            hex(s.value().as_bytes())
        ),
        Lit::Byte(b) => format!(
            "LIT Byte suffix={} value={}",
            suffix_or_dash(b.suffix()),
            hex(&[b.value()])
        ),
        Lit::Char(c) => {
            let mut buf = [0u8; 4];
            format!(
                "LIT Char suffix={} value={}",
                suffix_or_dash(c.suffix()),
                hex(c.value().encode_utf8(&mut buf).as_bytes())
            )
        }
        Lit::Int(i) => format!(
            "LIT Int suffix={} value={}",
            suffix_or_dash(i.suffix()),
            i.base10_digits()
        ),
        Lit::Float(f) => format!(
            "LIT Float suffix={} value={}",
            suffix_or_dash(f.suffix()),
            f.base10_digits()
        ),
        Lit::Bool(b) => format!("LIT Bool suffix=- value={}", b.value),
        Lit::Verbatim(token) => format!(
            "LIT Verbatim suffix=- value={}",
            hex(token.to_string().as_bytes())
        ),
        _ => format!(
            "LIT Verbatim suffix=- value={}",
            hex(lit.to_token_stream().to_string().as_bytes())
        ),
    };
    out.line(depth, &line);
}

fn binop_name(op: &BinOp) -> &'static str {
    match op {
        BinOp::Add(_) => "Add",
        BinOp::Sub(_) => "Sub",
        BinOp::Mul(_) => "Mul",
        BinOp::Div(_) => "Div",
        BinOp::Rem(_) => "Rem",
        BinOp::And(_) => "And",
        BinOp::Or(_) => "Or",
        BinOp::BitXor(_) => "BitXor",
        BinOp::BitAnd(_) => "BitAnd",
        BinOp::BitOr(_) => "BitOr",
        BinOp::Shl(_) => "Shl",
        BinOp::Shr(_) => "Shr",
        BinOp::Eq(_) => "Eq",
        BinOp::Lt(_) => "Lt",
        BinOp::Le(_) => "Le",
        BinOp::Ne(_) => "Ne",
        BinOp::Ge(_) => "Ge",
        BinOp::Gt(_) => "Gt",
        BinOp::AddAssign(_) => "AddAssign",
        BinOp::SubAssign(_) => "SubAssign",
        BinOp::MulAssign(_) => "MulAssign",
        BinOp::DivAssign(_) => "DivAssign",
        BinOp::RemAssign(_) => "RemAssign",
        BinOp::BitXorAssign(_) => "BitXorAssign",
        BinOp::BitAndAssign(_) => "BitAndAssign",
        BinOp::BitOrAssign(_) => "BitOrAssign",
        BinOp::ShlAssign(_) => "ShlAssign",
        BinOp::ShrAssign(_) => "ShrAssign",
        _ => "Verbatim",
    }
}

fn unop_name(op: &UnOp) -> &'static str {
    match op {
        UnOp::Deref(_) => "Deref",
        UnOp::Not(_) => "Not",
        UnOp::Neg(_) => "Neg",
        _ => "Verbatim",
    }
}

fn label_name(label: &Option<Label>) -> String {
    match label {
        Some(label) => format!("'{}", label.name.ident),
        None => "-".to_string(),
    }
}

fn lifetime_name(lt: &Option<Lifetime>) -> String {
    match lt {
        Some(lt) => format!("'{}", lt.ident),
        None => "-".to_string(),
    }
}

// ---------- blocks & statements ----------

fn dump_block(out: &mut Out, depth: usize, block: &Block) {
    out.line(depth, &format!("BLOCK stmts={}", block.stmts.len()));
    // Block inner attrs omitted on both sides (pirbaba-syn counts
    // but does not keep them; syn hoists fn/mod inner attrs onto
    // the item and its Block has no attrs field).
    for stmt in &block.stmts {
        dump_stmt(out, depth + 1, stmt);
    }
}

fn dump_stmt(out: &mut Out, depth: usize, stmt: &Stmt) {
    match stmt {
        Stmt::Local(local) => {
            out.line(depth, "STMT Local semi=1");
            dump_pat(out, depth + 1, &local.pat);
            if let Some(init) = &local.init {
                out.line(depth + 1, "INIT");
                dump_expr(out, depth + 2, &init.expr);
                if let Some((_, diverge)) = &init.diverge {
                    out.line(depth + 1, "ELSE");
                    dump_expr(out, depth + 2, diverge);
                }
            }
        }
        Stmt::Item(item) => {
            out.line(depth, "STMT Item semi=0");
            dump_item(out, depth + 1, item);
        }
        Stmt::Expr(expr, semi) => {
            out.line(depth, &format!("STMT Expr semi={}", b01(semi.is_some())));
            dump_expr(out, depth + 1, expr);
        }
        Stmt::Macro(m) => {
            out.line(
                depth,
                &format!("STMT Macro semi={}", b01(m.semi_token.is_some())),
            );
            dump_path(out, depth + 1, &m.mac.path);
            dump_macro(out, depth + 1, &m.mac);
        }
    }
}

// ---------- expressions ----------
// Child order = syn field order. Attrs on exprs are omitted
// (counted-not-kept on the Pirbaba side; documented normalization).

fn dump_expr(out: &mut Out, depth: usize, expr: &Expr) {
    match expr {
        Expr::Array(e) => {
            out.line(depth, "EXPR Array");
            for elem in &e.elems {
                dump_expr(out, depth + 1, elem);
            }
        }
        Expr::Assign(e) => {
            // syn 3 ExprAssign: left, eq_token, right (no op field).
            out.line(depth, "EXPR Assign");
            dump_expr(out, depth + 1, &e.left);
            dump_expr(out, depth + 1, &e.right);
        }
        Expr::Async(e) => {
            // Pirbaba side has one MOVE flag for async capture;
            // move= and capture= both carry it.
            out.line(depth, "EXPR Async");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS move={} capture={}",
                    b01(e.capture.is_some()),
                    b01(e.capture.is_some())
                ),
            );
            dump_block(out, depth + 1, &e.block);
        }
        Expr::Await(e) => {
            out.line(depth, "EXPR Await");
            dump_expr(out, depth + 1, &e.base);
        }
        Expr::Binary(e) => {
            out.line(depth, &format!("EXPR Binary op={}", binop_name(&e.op)));
            dump_expr(out, depth + 1, &e.left);
            dump_expr(out, depth + 1, &e.right);
        }
        Expr::Block(e) => {
            out.line(depth, &format!("EXPR Block label={}", label_name(&e.label)));
            dump_block(out, depth + 1, &e.block);
        }
        Expr::Break(e) => {
            out.line(
                depth,
                &format!("EXPR Break label={}", lifetime_name(&e.label)),
            );
            if let Some(expr) = &e.expr {
                dump_expr(out, depth + 1, expr);
            }
        }
        Expr::Call(e) => {
            out.line(depth, "EXPR Call");
            dump_expr(out, depth + 1, &e.func);
            for arg in &e.args {
                dump_expr(out, depth + 1, arg);
            }
        }
        Expr::Cast(e) => {
            out.line(depth, "EXPR Cast");
            dump_expr(out, depth + 1, &e.expr);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &e.ty);
        }
        Expr::Closure(e) => {
            out.line(depth, "EXPR Closure");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS move={} async={} const={}",
                    b01(e.capture.is_some()),
                    b01(e.asyncness.is_some()),
                    b01(e.constness.is_some())
                ),
            );
            if let Some(lifetimes) = &e.lifetimes {
                dump_for(out, depth + 1, lifetimes);
            }
            for input in &e.inputs {
                out.line(depth + 1, "PARAM");
                dump_pat(out, depth + 2, input);
            }
            if let ReturnType::Type(_, ty) = &e.output {
                out.line(depth + 1, "OUTPUT");
                dump_type(out, depth + 2, ty);
            }
            dump_expr(out, depth + 1, &e.body);
        }
        Expr::Const(e) => {
            out.line(depth, "EXPR Const");
            dump_block(out, depth + 1, &e.block);
        }
        Expr::Continue(e) => {
            out.line(
                depth,
                &format!("EXPR Continue label={}", lifetime_name(&e.label)),
            );
        }
        Expr::Field(e) => {
            out.line(
                depth,
                &format!("EXPR Field name={}", member_name(&e.member)),
            );
            dump_expr(out, depth + 1, &e.base);
        }
        Expr::ForLoop(e) => {
            out.line(
                depth,
                &format!("EXPR ForLoop label={}", label_name(&e.label)),
            );
            dump_pat(out, depth + 1, &e.pat);
            dump_expr(out, depth + 1, &e.expr);
            dump_block(out, depth + 1, &e.body);
        }
        Expr::Group(e) => {
            out.line(depth, "EXPR Group");
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::If(e) => {
            out.line(depth, "EXPR If");
            dump_expr(out, depth + 1, &e.cond);
            dump_block(out, depth + 1, &e.then_branch);
            if let Some((_, else_branch)) = &e.else_branch {
                out.line(depth + 1, "ELSE");
                dump_expr(out, depth + 2, else_branch);
            }
        }
        Expr::Index(e) => {
            out.line(depth, "EXPR Index");
            dump_expr(out, depth + 1, &e.expr);
            dump_expr(out, depth + 1, &e.index);
        }
        Expr::Infer(_) => out.line(depth, "EXPR Infer"),
        Expr::Let(e) => {
            out.line(depth, "EXPR Let");
            dump_pat(out, depth + 1, &e.pat);
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::Lit(e) => {
            out.line(depth, "EXPR Lit");
            dump_lit(out, depth + 1, &e.lit);
        }
        Expr::Loop(e) => {
            out.line(depth, &format!("EXPR Loop label={}", label_name(&e.label)));
            dump_block(out, depth + 1, &e.body);
        }
        Expr::Macro(e) => {
            out.line(depth, "EXPR Macro");
            dump_path(out, depth + 1, &e.mac.path);
            dump_macro(out, depth + 1, &e.mac);
        }
        Expr::Match(e) => {
            out.line(depth, "EXPR Match");
            dump_expr(out, depth + 1, &e.expr);
            for arm in &e.arms {
                // syn 3 Arm has no guard field: a guard is Pat::Guard
                // inside arm.pat.
                out.line(depth + 1, "ARM");
                dump_pat(out, depth + 2, &arm.pat);
                dump_expr(out, depth + 2, &arm.body);
            }
        }
        Expr::MethodCall(e) => {
            out.line(
                depth,
                &format!(
                    "EXPR MethodCall name={} turbofish={}",
                    e.method,
                    b01(e.turbofish.is_some())
                ),
            );
            dump_expr(out, depth + 1, &e.receiver);
            // Turbofish arguments have no accessor on the
            // Pirbaba side; only the turbofish= flag is dumped.
            for arg in &e.args {
                dump_expr(out, depth + 1, arg);
            }
        }
        Expr::Paren(e) => {
            out.line(depth, "EXPR Paren");
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::Path(e) => {
            out.line(depth, "EXPR Path");
            if let Some(qself) = &e.qself {
                dump_qself_expr_path(out, depth + 1, qself);
            }
            dump_path(out, depth + 1, &e.path);
        }
        Expr::Range(e) => {
            out.line(depth, "EXPR Range");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS closed={}",
                    b01(matches!(e.limits, RangeLimits::Closed(_)))
                ),
            );
            if let Some(start) = &e.start {
                out.line(depth + 1, "START");
                dump_expr(out, depth + 2, start);
            }
            if let Some(end) = &e.end {
                out.line(depth + 1, "END");
                dump_expr(out, depth + 2, end);
            }
        }
        Expr::RawAddr(e) => {
            // syn 3: and_token, raw, mutability: PointerMutability.
            out.line(depth, "EXPR RawAddr");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS mut={}",
                    b01(matches!(e.mutability, PointerMutability::Mut(_)))
                ),
            );
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::Reference(e) => {
            out.line(depth, "EXPR Reference");
            out.line(
                depth + 1,
                &format!("FLAGS mut={}", b01(e.mutability.is_some())),
            );
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::Repeat(e) => {
            out.line(depth, "EXPR Repeat");
            dump_expr(out, depth + 1, &e.expr);
            dump_expr(out, depth + 1, &e.len);
        }
        Expr::Return(e) => {
            out.line(depth, "EXPR Return");
            if let Some(expr) = &e.expr {
                dump_expr(out, depth + 1, expr);
            }
        }
        Expr::Struct(e) => {
            out.line(depth, "EXPR Struct");
            out.line(
                depth + 1,
                &format!("FLAGS rest={}", b01(e.rest.is_some())),
            );
            if e.qself.is_some() {
                dump_qself_flag_only(out, depth + 1);
            }
            dump_path(out, depth + 1, &e.path);
            for field in &e.fields {
                out.line(
                    depth + 1,
                    &format!(
                        "FIELD {} shorthand={}",
                        member_name(&field.member),
                        b01(field.colon_token.is_none())
                    ),
                );
                dump_expr(out, depth + 2, &field.expr);
            }
            if let Some(rest) = &e.rest {
                out.line(depth + 1, "REST");
                dump_expr(out, depth + 2, rest);
            }
        }
        Expr::Try(e) => {
            out.line(depth, "EXPR Try");
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::TryBlock(e) => {
            out.line(depth, "EXPR TryBlock");
            dump_block(out, depth + 1, &e.block);
        }
        Expr::Tuple(e) => {
            out.line(depth, "EXPR Tuple");
            for elem in &e.elems {
                dump_expr(out, depth + 1, elem);
            }
        }
        Expr::Unary(e) => {
            out.line(depth, &format!("EXPR Unary op={}", unop_name(&e.op)));
            dump_expr(out, depth + 1, &e.expr);
        }
        Expr::Unsafe(e) => {
            // syn 3 ExprUnsafe has no label field.
            out.line(depth, "EXPR Unsafe");
            dump_block(out, depth + 1, &e.block);
        }
        Expr::Verbatim(tokens) => {
            out.line(depth, "EXPR Verbatim");
            dump_tokens(out, depth + 1, tokens);
        }
        Expr::While(e) => {
            out.line(
                depth,
                &format!("EXPR While label={}", label_name(&e.label)),
            );
            dump_expr(out, depth + 1, &e.cond);
            dump_block(out, depth + 1, &e.body);
        }
        Expr::Yield(e) => {
            out.line(depth, "EXPR Yield");
            if let Some(expr) = &e.expr {
                dump_expr(out, depth + 1, expr);
            }
        }
        _ => {
            out.line(depth, "EXPR Verbatim");
            dump_tokens(out, depth + 1, &expr.to_token_stream());
        }
    }
}

// ---------- patterns ----------
// syn 3: PatLit = ExprLit, PatPath = ExprPath, PatRange = ExprRange,
// PatMacro = ExprMacro, PatConst = ExprConst (type aliases).

fn dump_pat(out: &mut Out, depth: usize, pat: &Pat) {
    match pat {
        Pat::Const(p) => {
            out.line(depth, "PAT Const");
            dump_block(out, depth + 1, &p.block);
        }
        Pat::Guard(p) => {
            out.line(depth, "PAT Guard");
            dump_pat(out, depth + 1, &p.pat);
            out.line(depth + 1, "GUARD");
            dump_expr(out, depth + 2, &p.guard);
        }
        Pat::Ident(p) => {
            out.line(
                depth,
                &format!(
                    "PAT Ident name={} ref={} mut={}",
                    p.ident,
                    b01(p.by_ref.is_some()),
                    b01(p.mutability.is_some())
                ),
            );
            if let Some((_, subpat)) = &p.subpat {
                dump_pat(out, depth + 1, subpat);
            }
        }
        Pat::Lit(p) => {
            out.line(depth, "PAT Lit");
            dump_lit(out, depth + 1, &p.lit);
        }
        Pat::Macro(p) => {
            out.line(depth, "PAT Macro");
            dump_path(out, depth + 1, &p.mac.path);
            dump_macro(out, depth + 1, &p.mac);
        }
        Pat::Or(p) => {
            out.line(depth, "PAT Or");
            out.line(
                depth + 1,
                &format!("FLAGS leading={}", b01(p.leading_vert.is_some())),
            );
            for case in &p.cases {
                dump_pat(out, depth + 1, case);
            }
        }
        Pat::Paren(p) => {
            out.line(depth, "PAT Paren");
            dump_pat(out, depth + 1, &p.pat);
        }
        Pat::Path(p) => {
            out.line(depth, "PAT Path");
            if p.qself.is_some() {
                dump_qself_flag_only(out, depth + 1);
            }
            dump_path(out, depth + 1, &p.path);
        }
        Pat::Range(p) => {
            out.line(depth, "PAT Range");
            out.line(
                depth + 1,
                &format!(
                    "FLAGS closed={}",
                    b01(matches!(p.limits, RangeLimits::Closed(_)))
                ),
            );
            if let Some(start) = &p.start {
                out.line(depth + 1, "START");
                dump_expr(out, depth + 2, start);
            }
            if let Some(end) = &p.end {
                out.line(depth + 1, "END");
                dump_expr(out, depth + 2, end);
            }
        }
        Pat::Reference(p) => {
            out.line(depth, "PAT Reference");
            out.line(
                depth + 1,
                &format!("FLAGS mut={}", b01(p.mutability.is_some())),
            );
            dump_pat(out, depth + 1, &p.pat);
        }
        Pat::Rest(_) => out.line(depth, "PAT Rest"),
        Pat::Slice(p) => {
            out.line(depth, "PAT Slice");
            for elem in &p.elems {
                dump_pat(out, depth + 1, elem);
            }
        }
        Pat::Struct(p) => {
            out.line(depth, "PAT Struct");
            out.line(
                depth + 1,
                &format!("FLAGS rest={}", b01(p.rest.is_some())),
            );
            if p.qself.is_some() {
                dump_qself_flag_only(out, depth + 1);
            }
            dump_path(out, depth + 1, &p.path);
            for field in &p.fields {
                out.line(
                    depth + 1,
                    &format!(
                        "FIELD {} shorthand={}",
                        member_name(&field.member),
                        b01(field.colon_token.is_none())
                    ),
                );
                dump_pat(out, depth + 2, &field.pat);
            }
        }
        Pat::Tuple(p) => {
            out.line(depth, "PAT Tuple");
            for elem in &p.elems {
                dump_pat(out, depth + 1, elem);
            }
        }
        Pat::TupleStruct(p) => {
            out.line(depth, "PAT TupleStruct");
            if p.qself.is_some() {
                dump_qself_flag_only(out, depth + 1);
            }
            dump_path(out, depth + 1, &p.path);
            for elem in &p.elems {
                dump_pat(out, depth + 1, elem);
            }
        }
        Pat::Type(p) => {
            out.line(depth, "PAT Type");
            dump_pat(out, depth + 1, &p.pat);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &p.ty);
        }
        Pat::Verbatim(tokens) => {
            out.line(depth, "PAT Verbatim");
            dump_tokens(out, depth + 1, tokens);
        }
        Pat::Wild(_) => out.line(depth, "PAT Wild"),
        _ => {
            out.line(depth, "PAT Verbatim");
            dump_tokens(out, depth + 1, &pat.to_token_stream());
        }
    }
}

// ---------- fn signatures / fields ----------

fn sig_flags(sig: &Signature, defaultness: bool) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if sig.constness.is_some() {
        flags.push("const");
    }
    if sig.asyncness.is_some() {
        flags.push("async");
    }
    if safety_unsafe(&sig.safety) {
        flags.push("unsafe");
    }
    if sig.abi.is_some() {
        flags.push("extern");
    }
    if defaultness {
        flags.push("default");
    }
    flags
}

fn dump_sig_inputs(out: &mut Out, depth: usize, sig: &Signature) {
    // Variadic fn: pirbaba-syn's fn-input parser has no `...`
    // handling, so structured inputs fail as a whole and the
    // fallback keeps only a count — the Pirbaba dump emits no
    // INPUT lines at all for such a fn (item or member). Match
    // that lossy shape instead of inventing a variadic line.
    if sig.variadic.is_none() {
        for input in &sig.inputs {
            match input {
                FnArg::Receiver(receiver) => {
                    let (is_ref, is_mut, lifetime, typed) = match &receiver.kind {
                        ReceiverKind::Value => {
                            (false, receiver.mutability.is_some(), None, None)
                        }
                        ReceiverKind::Reference(_, lifetime, mutability) => {
                            (true, mutability.is_some(), lifetime.as_ref(), None)
                        }
                        ReceiverKind::Typed(_, ty) => (
                            false,
                            receiver.mutability.is_some(),
                            None,
                            Some(ty.as_ref()),
                        ),
                        _ => (false, receiver.mutability.is_some(), None, None),
                    };
                    let lifetime = match lifetime {
                        Some(lt) => format!("'{}", lt.ident),
                        None => "-".to_string(),
                    };
                    out.line(
                        depth,
                        &format!(
                            "INPUT receiver ref={} mut={} lifetime={}",
                            b01(is_ref),
                            b01(is_mut),
                            lifetime
                        ),
                    );
                    if let Some(ty) = typed {
                        out.line(depth + 1, "TYPE");
                        dump_type(out, depth + 2, ty);
                    }
                }
                FnArg::Typed(pat_type) => {
                    out.line(depth, "INPUT typed");
                    dump_pat(out, depth + 1, &pat_type.pat);
                    dump_type(out, depth + 1, &pat_type.ty);
                }
            }
        }
    }
    if let ReturnType::Type(_, ty) = &sig.output {
        out.line(depth, "OUTPUT");
        dump_type(out, depth + 1, ty);
    }
}

/// Member fn inputs: pirbaba-syn member conversion keeps only
/// the canonical input text (no structured receiver/pat), so
/// each INPUT wraps the FnArg token lines, receiver and typed
/// uniform. Attrs stripped (counted-not-kept Pirbaba side).
/// Variadic: no INPUT lines, same loss as dump_sig_inputs.
fn dump_member_sig_inputs(out: &mut Out, depth: usize, sig: &Signature) {
    if sig.variadic.is_none() {
        for input in &sig.inputs {
            out.line(depth, "INPUT");
            let mut arg = input.clone();
            match &mut arg {
                FnArg::Receiver(receiver) => receiver.attrs.clear(),
                FnArg::Typed(pat_type) => pat_type.attrs.clear(),
            }
            dump_tokens(out, depth + 1, &arg.to_token_stream());
        }
    }
    if let ReturnType::Type(_, ty) = &sig.output {
        out.line(depth, "OUTPUT");
        dump_type(out, depth + 1, ty);
    }
}

fn dump_field_member(out: &mut Out, depth: usize, field: &Field) {
    // No flags field and no attr lines: pirbaba-syn field
    // members carry name/vis/type only.
    let name = match &field.ident {
        Some(ident) => ident.to_string(),
        None => "-".to_string(),
    };
    out.line(
        depth,
        &format!("MEMBER Field name={} vis={}", name, vis_name(&field.vis)),
    );
    dump_type(out, depth + 1, &field.ty);
}

fn fields_flag(fields: &Fields) -> &'static str {
    match fields {
        Fields::Named(_) => "named",
        Fields::Unnamed(_) => "tuple",
        Fields::Unit => "unit",
    }
}

fn dump_fields(out: &mut Out, depth: usize, fields: &Fields) {
    for field in fields.iter() {
        dump_field_member(out, depth, field);
    }
}

// ---------- members (impl / trait / foreign) ----------
// pirbaba-syn member conversion drops member flags
// (const/async/unsafe/default/extern, static mut), attrs, and
// structured fn inputs. The dump spec therefore is: header
// flags always `-`, no attr lines, fn INPUT lines wrap the
// canonical input tokens, and macro/verbatim members use the
// conversion shapes below. Generics/where do survive
// conversion and are dumped structured.

fn member_header(out: &mut Out, depth: usize, kind: &str, name: &str, vis: &Visibility) {
    out.line(
        depth,
        &format!(
            "MEMBER {} name={} vis={} flags=-",
            kind,
            name,
            vis_name(vis)
        ),
    );
}

fn dump_member_macro(out: &mut Out, depth: usize, mac: &Macro) {
    member_header(out, depth, "Macro", "-", &Visibility::Inherited);
    out.line(depth + 1, "MACRO none");
    dump_tokens(out, depth + 2, &mac.to_token_stream());
}

fn dump_member_verbatim(out: &mut Out, depth: usize, tokens: &TokenStream) {
    member_header(out, depth, "Item", "-", &Visibility::Inherited);
    out.line(depth + 1, "DETAIL");
    dump_tokens(out, depth + 2, tokens);
}

fn dump_impl_item(out: &mut Out, depth: usize, item: &ImplItem) {
    match item {
        ImplItem::Const(c) => {
            member_header(out, depth, "Const", &c.ident.to_string(), &c.vis);
            dump_generics(out, depth + 1, &c.generics);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &c.ty);
            out.line(depth + 1, "INIT");
            dump_expr(out, depth + 2, &c.expr);
        }
        ImplItem::Fn(f) => {
            member_header(out, depth, "Fn", &f.sig.ident.to_string(), &f.vis);
            dump_generics(out, depth + 1, &f.sig.generics);
            dump_member_sig_inputs(out, depth + 1, &f.sig);
            dump_block(out, depth + 1, &f.block);
        }
        ImplItem::Type(t) => {
            member_header(out, depth, "Type", &t.ident.to_string(), &t.vis);
            dump_generics(out, depth + 1, &t.generics);
            out.line(depth + 1, "TARGET");
            dump_type(out, depth + 2, &t.ty);
        }
        ImplItem::Macro(m) => dump_member_macro(out, depth, &m.mac),
        ImplItem::Verbatim(tokens) => dump_member_verbatim(out, depth, tokens),
        _ => dump_member_verbatim(out, depth, &item.to_token_stream()),
    }
}

fn dump_trait_item(out: &mut Out, depth: usize, item: &TraitItem) {
    // Trait members have no visibility in syn: vis=inherited.
    match item {
        TraitItem::Const(c) => {
            member_header(
                out,
                depth,
                "Const",
                &c.ident.to_string(),
                &Visibility::Inherited,
            );
            dump_generics(out, depth + 1, &c.generics);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &c.ty);
            if let Some((_, default)) = &c.default {
                out.line(depth + 1, "INIT");
                dump_expr(out, depth + 2, default);
            }
        }
        TraitItem::Fn(f) => {
            member_header(
                out,
                depth,
                "Fn",
                &f.sig.ident.to_string(),
                &Visibility::Inherited,
            );
            dump_generics(out, depth + 1, &f.sig.generics);
            dump_member_sig_inputs(out, depth + 1, &f.sig);
            if let Some(block) = &f.default {
                dump_block(out, depth + 1, block);
            }
        }
        TraitItem::Type(t) => {
            member_header(
                out,
                depth,
                "Type",
                &t.ident.to_string(),
                &Visibility::Inherited,
            );
            dump_generics(out, depth + 1, &t.generics);
            dump_bounds(out, depth + 1, &t.bounds);
            if let Some((_, default)) = &t.default {
                out.line(depth + 1, "TARGET");
                dump_type(out, depth + 2, default);
            }
        }
        TraitItem::Macro(m) => dump_member_macro(out, depth, &m.mac),
        TraitItem::Verbatim(tokens) => dump_member_verbatim(out, depth, tokens),
        _ => dump_member_verbatim(out, depth, &item.to_token_stream()),
    }
}

fn dump_foreign_item(out: &mut Out, depth: usize, item: &ForeignItem) {
    match item {
        ForeignItem::Fn(f) => {
            member_header(out, depth, "Fn", &f.sig.ident.to_string(), &f.vis);
            dump_generics(out, depth + 1, &f.sig.generics);
            dump_member_sig_inputs(out, depth + 1, &f.sig);
        }
        // Foreign static converts to a Const member on the
        // Pirbaba side (static -> SYN_MEMBER_CONST): TYPE only,
        // no INIT (a foreign static has no initializer).
        ForeignItem::Static(s) => {
            member_header(out, depth, "Const", &s.ident.to_string(), &s.vis);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &s.ty);
        }
        // Foreign type: bounds holder is empty and there is no
        // target type node on the Pirbaba side, so generics
        // only — no BOUND lines, no TARGET.
        ForeignItem::Type(t) => {
            member_header(out, depth, "Type", &t.ident.to_string(), &t.vis);
            dump_generics(out, depth + 1, &t.generics);
        }
        ForeignItem::Macro(m) => dump_member_macro(out, depth, &m.mac),
        ForeignItem::Verbatim(tokens) => dump_member_verbatim(out, depth, tokens),
        _ => dump_member_verbatim(out, depth, &item.to_token_stream()),
    }
}

// ---------- use trees ----------

fn flatten_use(
    out: &mut Out,
    depth: usize,
    prefix: &str,
    leading: bool,
    tree: &UseTree,
) {
    let join = |prefix: &str, name: &str| -> String {
        if prefix.is_empty() {
            if leading {
                format!("::{}", name)
            } else {
                name.to_string()
            }
        } else {
            format!("{}::{}", prefix, name)
        }
    };
    match tree {
        UseTree::Path(p) => {
            let next = join(prefix, &p.ident.to_string());
            flatten_use(out, depth, &next, leading, &p.tree);
        }
        UseTree::Name(n) => {
            // `self` leaf resolves to the parent path.
            let path = if n.ident == "self" && !prefix.is_empty() {
                prefix.to_string()
            } else {
                join(prefix, &n.ident.to_string())
            };
            out.line(depth, &format!("FLAT {} rename=-", path));
        }
        UseTree::Rename(r) => {
            let path = if r.ident == "self" && !prefix.is_empty() {
                prefix.to_string()
            } else {
                join(prefix, &r.ident.to_string())
            };
            out.line(depth, &format!("FLAT {} rename={}", path, r.rename));
        }
        UseTree::Glob(_) => {
            let path = if prefix.is_empty() {
                if leading {
                    "::*".to_string()
                } else {
                    "*".to_string()
                }
            } else {
                format!("{}::*", prefix)
            };
            out.line(depth, &format!("FLAT {} rename=-", path));
        }
        UseTree::Group(g) => {
            for item in &g.items {
                flatten_use(out, depth, prefix, leading, item);
            }
        }
    }
}

// ---------- derive input (Step 6) ----------
// Every Struct/Enum/Union ITEM tree ends with a DERIVE subtree
// built from the item converted to syn::DeriveInput, so the
// differential also proves DeriveInput itself (attrs/vis/ident/
// generics/data as one value) and Generics::split_for_impl,
// not just the item shapes above. Item attrs therefore repeat
// here as DeriveInput.attrs, and field/variant attrs are
// compared here (DFIELD/DVARIANT) even though the MEMBER
// section above omits them. The split parts are dumped as
// token lines of their quote token streams, like BOUND/FOR.

/// Paths named by `#[derive(...)]` attrs, in attr order. Only
/// an attr whose path is exactly `derive` (one segment, no
/// leading colon, no segment arguments) counts. A derive attr
/// whose arguments do not parse as a comma-separated path list
/// contributes no paths (the corpus is valid; there is no
/// error line in the spec for this). Each path is canonicalized
/// to its segments joined by `::` with no spaces (a leading
/// colon is kept, segment arguments are dropped), matching
/// pirbaba-syn's derive-path extraction.
fn derive_paths(attrs: &[Attribute]) -> Vec<String> {
    let mut paths = Vec::new();
    for attr in attrs {
        let path = attr.path();
        let is_derive = path.leading_colon.is_none()
            && path.segments.len() == 1
            && path.segments[0].ident == "derive"
            && matches!(path.segments[0].arguments, PathArguments::None);
        if !is_derive {
            continue;
        }
        if let Ok(parsed) = attr.parse_args_with(
            punctuated::Punctuated::<Path, Token![,]>::parse_terminated,
        ) {
            for derive_path in &parsed {
                paths.push(path_canonical(derive_path));
            }
        }
    }
    paths
}

fn dump_dfield(out: &mut Out, depth: usize, field: &Field) {
    let name = match &field.ident {
        Some(ident) => ident.to_string(),
        None => "-".to_string(),
    };
    out.line(
        depth,
        &format!("DFIELD name={} vis={}", name, vis_name(&field.vis)),
    );
    dump_attrs(out, depth + 1, &field.attrs);
    dump_type(out, depth + 1, &field.ty);
    if let Some((_, default)) = &field.default {
        out.line(depth + 1, "DEFAULT");
        dump_expr(out, depth + 2, default);
    }
}

fn dump_dvariant(out: &mut Out, depth: usize, variant: &Variant) {
    out.line(
        depth,
        &format!(
            "DVARIANT name={} fields={}",
            variant.ident,
            fields_flag(&variant.fields)
        ),
    );
    dump_attrs(out, depth + 1, &variant.attrs);
    for field in variant.fields.iter() {
        dump_dfield(out, depth + 1, field);
    }
    if let Some((_, discriminant)) = &variant.discriminant {
        out.line(depth + 1, "DISCR");
        dump_expr(out, depth + 2, discriminant);
    }
}

/// `depth` is the DERIVE line's depth (item depth + 1); its
/// children sit at depth + 1, theirs at depth + 2, and so on.
fn dump_derive(out: &mut Out, depth: usize, input: &DeriveInput) {
    let (data_name, fields_name, semi) = match &input.data {
        Data::Struct(data) => (
            "Struct",
            fields_flag(&data.fields),
            data.semi_token.is_some(),
        ),
        Data::Enum(_) => ("Enum", "-", false),
        Data::Union(_) => ("Union", "named", false),
    };
    out.line(
        depth,
        &format!(
            "DERIVE data={} name={} vis={} fields={} semi={}",
            data_name,
            input.ident,
            vis_name(&input.vis),
            fields_name,
            b01(semi)
        ),
    );
    dump_attrs(out, depth + 1, &input.attrs);
    for path in derive_paths(&input.attrs) {
        out.line(depth + 1, &format!("DERIVE_PATH {}", path));
    }
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    out.line(depth + 1, "IMPL_GENERICS");
    dump_tokens(out, depth + 2, &impl_generics.to_token_stream());
    out.line(depth + 1, "TY_GENERICS");
    dump_tokens(out, depth + 2, &ty_generics.to_token_stream());
    out.line(depth + 1, "TURBOFISH");
    dump_tokens(
        out,
        depth + 2,
        &ty_generics.as_turbofish().to_token_stream(),
    );
    out.line(depth + 1, "WHERE_CLAUSE");
    // An absent or empty where clause prints no token lines
    // (an empty one would otherwise emit a lone `where`).
    if let Some(where_clause) = where_clause {
        if !where_clause.predicates.is_empty() {
            dump_tokens(out, depth + 2, &where_clause.to_token_stream());
        }
    }
    match &input.data {
        Data::Struct(data) => {
            for field in data.fields.iter() {
                dump_dfield(out, depth + 1, field);
            }
        }
        Data::Enum(data) => {
            for variant in &data.variants {
                dump_dvariant(out, depth + 1, variant);
            }
        }
        Data::Union(data) => {
            for field in &data.fields.named {
                dump_dfield(out, depth + 1, field);
            }
        }
    }
}

// ---------- items ----------

fn item_header(
    out: &mut Out,
    depth: usize,
    kind: &str,
    name: &str,
    vis: &Visibility,
    flags: &[&str],
) {
    out.line(
        depth,
        &format!(
            "ITEM {} name={} vis={} flags={}",
            kind,
            name,
            vis_name(vis),
            flags_str(flags)
        ),
    );
}

fn dump_item(out: &mut Out, depth: usize, item: &Item) {
    match item {
        Item::Const(c) => {
            let mut flags = Vec::new();
            if c.modifiers.defaultness.is_some() {
                flags.push("default");
            }
            item_header(out, depth, "Const", &c.ident.to_string(), &c.vis, &flags);
            dump_attrs(out, depth + 1, &c.attrs);
            dump_generics(out, depth + 1, &c.generics);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &c.ty);
            out.line(depth + 1, "INIT");
            dump_expr(out, depth + 2, &c.expr);
        }
        Item::Enum(e) => {
            item_header(out, depth, "Enum", &e.ident.to_string(), &e.vis, &[]);
            dump_attrs(out, depth + 1, &e.attrs);
            dump_generics(out, depth + 1, &e.generics);
            for variant in &e.variants {
                // No flags field, no attr lines (pirbaba-syn
                // variant members carry name/payload/discr).
                out.line(
                    depth + 1,
                    &format!("MEMBER Variant name={} vis=inherited", variant.ident),
                );
                match &variant.fields {
                    Fields::Named(_) => dump_fields(out, depth + 2, &variant.fields),
                    Fields::Unnamed(_) => {
                        for field in variant.fields.iter() {
                            dump_type(out, depth + 2, &field.ty);
                        }
                    }
                    Fields::Unit => {}
                }
                if let Some((_, discriminant)) = &variant.discriminant {
                    out.line(depth + 2, "DISCR");
                    dump_expr(out, depth + 3, discriminant);
                }
            }
            dump_derive(out, depth + 1, &DeriveInput::from(e.clone()));
        }
        Item::ExternCrate(e) => {
            // No extern flag: pirbaba-syn's modifier loop does
            // not set it for extern crate / foreign mod.
            item_header(
                out,
                depth,
                "ExternCrate",
                &e.ident.to_string(),
                &e.vis,
                &[],
            );
            dump_attrs(out, depth + 1, &e.attrs);
            let rename = match &e.rename {
                Some((_, ident)) => ident.to_string(),
                None => "-".to_string(),
            };
            out.line(depth + 1, &format!("RENAME {}", rename));
        }
        Item::Fn(f) => {
            let flags = sig_flags(&f.sig, f.modifiers.defaultness.is_some());
            item_header(out, depth, "Fn", &f.sig.ident.to_string(), &f.vis, &flags);
            dump_attrs(out, depth + 1, &f.attrs);
            dump_generics(out, depth + 1, &f.sig.generics);
            dump_sig_inputs(out, depth + 1, &f.sig);
            dump_block(out, depth + 1, &f.block);
        }
        Item::ForeignMod(m) => {
            let mut flags = Vec::new();
            if m.unsafety.is_some() {
                flags.push("unsafe");
            }
            item_header(out, depth, "ForeignMod", "-", &Visibility::Inherited, &flags);
            dump_attrs(out, depth + 1, &m.attrs);
            let abi = match &m.abi.name {
                Some(name) => hex(name.value().as_bytes()),
                None => "-".to_string(),
            };
            out.line(depth + 1, &format!("ABI {}", abi));
            for foreign in &m.items {
                dump_foreign_item(out, depth + 1, foreign);
            }
        }
        Item::Impl(i) => {
            let mut flags = Vec::new();
            if i.unsafety.is_some() {
                flags.push("unsafe");
            }
            if i.modifiers.polarity.is_some() {
                flags.push("negative");
            }
            if i.modifiers.defaultness.is_some() {
                flags.push("default");
            }
            item_header(out, depth, "Impl", "-", &Visibility::Inherited, &flags);
            dump_attrs(out, depth + 1, &i.attrs);
            dump_generics(out, depth + 1, &i.generics);
            if let Some((path, _)) = &i.trait_ {
                out.line(depth + 1, "TRAIT");
                // Trait path dumped as a TYPE Path tree (spec).
                let ty = Type::Path(TypePath {
                    attrs: Vec::new(),
                    qself: None,
                    path: path.clone(),
                });
                dump_type(out, depth + 2, &ty);
            }
            out.line(depth + 1, "SELF");
            dump_type(out, depth + 2, &i.self_ty);
            for member in &i.items {
                dump_impl_item(out, depth + 1, member);
            }
        }
        Item::Macro(m) => {
            // syn 3 ItemMacro: ident is Some only for macro_rules!;
            // a macro call item has ident None (name=-).
            let name = match &m.ident {
                Some(ident) => ident.to_string(),
                None => "-".to_string(),
            };
            item_header(out, depth, "Macro", &name, &Visibility::Inherited, &[]);
            dump_attrs(out, depth + 1, &m.attrs);
            dump_macro(out, depth + 1, &m.mac);
        }
        Item::Mod(m) => {
            let mut flags = Vec::new();
            if m.unsafety.is_some() {
                flags.push("unsafe");
            }
            if m.content.is_some() {
                flags.push("inline");
            }
            item_header(out, depth, "Mod", &m.ident.to_string(), &m.vis, &flags);
            dump_attrs(out, depth + 1, &m.attrs);
            if let Some((_, items)) = &m.content {
                for inner in items {
                    dump_item(out, depth + 1, inner);
                }
            }
        }
        Item::Static(s) => {
            let mut flags = Vec::new();
            if matches!(s.mutability, StaticMutability::Mut(_)) {
                flags.push("mut");
            }
            item_header(out, depth, "Static", &s.ident.to_string(), &s.vis, &flags);
            dump_attrs(out, depth + 1, &s.attrs);
            out.line(depth + 1, "TYPE");
            dump_type(out, depth + 2, &s.ty);
            out.line(depth + 1, "INIT");
            dump_expr(out, depth + 2, &s.expr);
        }
        Item::Struct(s) => {
            item_header(
                out,
                depth,
                "Struct",
                &s.ident.to_string(),
                &s.vis,
                &[fields_flag(&s.fields)],
            );
            dump_attrs(out, depth + 1, &s.attrs);
            dump_generics(out, depth + 1, &s.generics);
            dump_fields(out, depth + 1, &s.fields);
            dump_derive(out, depth + 1, &DeriveInput::from(s.clone()));
        }
        Item::Trait(t) => {
            let mut flags = Vec::new();
            if t.unsafety.is_some() {
                flags.push("unsafe");
            }
            // TraitModifiers.auto_token is not in the spec flag set;
            // auto traits are only visible in TOKENS.
            item_header(out, depth, "Trait", &t.ident.to_string(), &t.vis, &flags);
            dump_attrs(out, depth + 1, &t.attrs);
            dump_generics(out, depth + 1, &t.generics);
            dump_bounds(out, depth + 1, &t.supertraits);
            for member in &t.items {
                dump_trait_item(out, depth + 1, member);
            }
        }
        Item::TraitAlias(t) => {
            item_header(out, depth, "TraitAlias", &t.ident.to_string(), &t.vis, &[]);
            dump_attrs(out, depth + 1, &t.attrs);
            dump_generics(out, depth + 1, &t.generics);
            dump_bounds(out, depth + 1, &t.bounds);
        }
        Item::Type(t) => {
            let mut flags = Vec::new();
            if t.modifiers.defaultness.is_some() {
                flags.push("default");
            }
            item_header(out, depth, "Type", &t.ident.to_string(), &t.vis, &flags);
            dump_attrs(out, depth + 1, &t.attrs);
            dump_generics(out, depth + 1, &t.generics);
            out.line(depth + 1, "TARGET");
            dump_type(out, depth + 2, &t.ty);
        }
        Item::Union(u) => {
            item_header(
                out,
                depth,
                "Union",
                &u.ident.to_string(),
                &u.vis,
                &["named"],
            );
            dump_attrs(out, depth + 1, &u.attrs);
            dump_generics(out, depth + 1, &u.generics);
            for field in &u.fields.named {
                dump_field_member(out, depth + 1, field);
            }
            dump_derive(out, depth + 1, &DeriveInput::from(u.clone()));
        }
        Item::Use(u) => {
            item_header(out, depth, "Use", "-", &u.vis, &[]);
            dump_attrs(out, depth + 1, &u.attrs);
            out.line(
                depth + 1,
                &format!("USE leading={}", b01(u.leading_colon.is_some())),
            );
            flatten_use(out, depth + 1, "", u.leading_colon.is_some(), &u.tree);
        }
        Item::Verbatim(tokens) => {
            item_header(out, depth, "Verbatim", "-", &Visibility::Inherited, &[]);
            dump_tokens(out, depth + 1, tokens);
        }
        _ => {
            item_header(out, depth, "Verbatim", "-", &Visibility::Inherited, &[]);
            dump_tokens(out, depth + 1, &item.to_token_stream());
        }
    }
}

// ---------- main ----------

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: syn-oracle <file.rs>");
        exit(2);
    }
    let raw = match std::fs::read(&args[1]) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("syn-oracle: cannot read {}: {}", args[1], err);
            exit(2);
        }
    };
    // Invalid UTF-8: treat as tokenize error (dump encodes it).
    let text = match String::from_utf8(raw) {
        Ok(text) => text,
        Err(_) => {
            print!("DUMP1\nTOKEN_ERROR\n");
            return;
        }
    };
    // Strip UTF-8 BOM.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();

    // Shebang: first line starts with #! and not #![ .
    let (shebang, token_text) = {
        let first_line_end = text.find('\n').unwrap_or(text.len());
        let first_line = &text[..first_line_end];
        if first_line.starts_with("#!") && !first_line.starts_with("#![") {
            let rest = if first_line_end < text.len() {
                &text[first_line_end + 1..]
            } else {
                ""
            };
            (Some(first_line.to_string()), rest.to_string())
        } else {
            (None, text.clone())
        }
    };

    let tokens = match TokenStream::from_str(&token_text) {
        Ok(tokens) => tokens,
        Err(_) => {
            print!("DUMP1\nTOKEN_ERROR\n");
            return;
        }
    };

    let mut out = Out { buf: String::new() };
    out.line(0, "DUMP1");
    out.line(0, "TOKENS");
    dump_tokens(&mut out, 1, &tokens);

    // syn parses the original text (shebang included); its shebang
    // field is cross-checked only via our own detection above, which
    // is what the dump reports (both sides detect identically).
    let file = match syn::parse_file(&text) {
        Ok(file) => file,
        Err(_) => {
            out.line(0, "FILE_ERROR");
            print!("{}", out.buf);
            return;
        }
    };

    let shebang_hex = match &shebang {
        Some(line) => hex(line.as_bytes()),
        None => "-".to_string(),
    };
    out.line(
        0,
        &format!("FILE shebang={} attrs={}", shebang_hex, file.attrs.len()),
    );
    dump_attrs(&mut out, 1, &file.attrs);
    out.line(0, &format!("ITEMS {}", file.items.len()));
    for item in &file.items {
        dump_item(&mut out, 1, item);
    }
    print!("{}", out.buf);
}
