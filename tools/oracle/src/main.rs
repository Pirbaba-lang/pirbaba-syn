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
//! Parsed files end with a VISIT section (Step 7): total event
//! count, per-kind counts in kind-id order, and a sequence hash
//! over (kind, depth) from syn::visit::Visit; see dump_visit.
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

fn meta_kind_name(meta: &Meta) -> &'static str {
    match meta {
        Meta::Path(_) => "Path",
        Meta::List(_) => "List",
        Meta::NameValue(_) => "NameValue",
    }
}

fn meta_delim_name(meta: &Meta) -> &'static str {
    match meta {
        Meta::List(list) => match &list.delimiter {
            MacroDelimiter::Paren(_) => "paren",
            MacroDelimiter::Bracket(_) => "bracket",
            MacroDelimiter::Brace(_) => "brace",
        },
        _ => "none",
    }
}

fn expr_kind_name(e: &Expr) -> &'static str {
    match e {
        Expr::Array(_) => "Array",
        Expr::Assign(_) => "Assign",
        Expr::Async(_) => "Async",
        Expr::Await(_) => "Await",
        Expr::Binary(_) => "Binary",
        Expr::Block(_) => "Block",
        Expr::Break(_) => "Break",
        Expr::Call(_) => "Call",
        Expr::Cast(_) => "Cast",
        Expr::Closure(_) => "Closure",
        Expr::Const(_) => "Const",
        Expr::Continue(_) => "Continue",
        Expr::Field(_) => "Field",
        Expr::ForLoop(_) => "ForLoop",
        Expr::Group(_) => "Group",
        Expr::If(_) => "If",
        Expr::Index(_) => "Index",
        Expr::Infer(_) => "Infer",
        Expr::Let(_) => "Let",
        Expr::Lit(_) => "Lit",
        Expr::Loop(_) => "Loop",
        Expr::Macro(_) => "Macro",
        Expr::Match(_) => "Match",
        Expr::MethodCall(_) => "MethodCall",
        Expr::Paren(_) => "Paren",
        Expr::Path(_) => "Path",
        Expr::Range(_) => "Range",
        Expr::RawAddr(_) => "RawAddr",
        Expr::Reference(_) => "Reference",
        Expr::Repeat(_) => "Repeat",
        Expr::Return(_) => "Return",
        Expr::Struct(_) => "Struct",
        Expr::Try(_) => "Try",
        Expr::TryBlock(_) => "TryBlock",
        Expr::Tuple(_) => "Tuple",
        Expr::Unary(_) => "Unary",
        Expr::Unsafe(_) => "Unsafe",
        Expr::Verbatim(_) => "Verbatim",
        Expr::While(_) => "While",
        Expr::Yield(_) => "Yield",
        _ => "Verbatim",
    }
}

// Step 8 META subtree: structured Meta under each ATTR.
// Nested list items via Punctuated<Meta, Comma> (the
// parse_args shape); parse failure is META_ITEMS_ERROR.
fn dump_meta_item(out: &mut Out, depth: usize, meta: &Meta) {
    out.line(
        depth,
        &format!(
            "META_ITEM {} {} delim={}",
            path_canonical(meta.path()),
            meta_kind_name(meta),
            meta_delim_name(meta)
        ),
    );
    match meta {
        Meta::List(list) => dump_meta_items(out, depth + 1, list),
        Meta::NameValue(nv) => {
            out.line(depth + 1, &format!("META_VALUE {}", expr_kind_name(&nv.value)));
        }
        Meta::Path(_) => {}
    }
}

fn dump_meta_items(out: &mut Out, depth: usize, list: &MetaList) {
    match list.parse_args_with(punctuated::Punctuated::<Meta, Token![,]>::parse_terminated) {
        Ok(items) => {
            for item in items.iter() {
                dump_meta_item(out, depth, item);
            }
        }
        Err(_) => out.line(depth, "META_ITEMS_ERROR"),
    }
}

fn dump_meta_subtree(out: &mut Out, depth: usize, attr: &Attribute) {
    let style = match &attr.style {
        AttrStyle::Inner(_) => "inner",
        AttrStyle::Outer => "outer",
    };
    out.line(
        depth + 1,
        &format!(
            "META {} delim={} style={}",
            meta_kind_name(&attr.meta),
            meta_delim_name(&attr.meta),
            style
        ),
    );
    if let Meta::List(list) = &attr.meta {
        dump_meta_items(out, depth + 2, list);
    }
}

fn dump_attr(out: &mut Out, depth: usize, attr: &Attribute) {
    // Step 8: AttrStyle + delimiter + nested meta structure
    // are dumped in the META subtree after the spec children.
    let (kind, path) = match &attr.meta {
        Meta::Path(p) => ("Path", p),
        Meta::List(l) => ("List", &l.path),
        Meta::NameValue(nv) => ("NameValue", &nv.path),
    };
    out.line(depth, &format!("ATTR {} {}", path_canonical(path), kind));
    match &attr.meta {
        Meta::Path(_) => {}
        Meta::List(list) => {
            // Token lines; delimiter in META subtree.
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
                } else {
                    dump_expr(out, depth + 1, &nv.value);
                }
            } else {
                dump_expr(out, depth + 1, &nv.value);
            }
        }
    }
    dump_meta_subtree(out, depth, attr);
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
/// uniform. Attrs included (retained Pirbaba side, Step 14).
/// Variadic: no INPUT lines, same loss as dump_sig_inputs.
fn dump_member_sig_inputs(out: &mut Out, depth: usize, sig: &Signature) {
    if sig.variadic.is_none() {
        for input in &sig.inputs {
            out.line(depth, "INPUT");
            dump_tokens(out, depth + 1, &input.to_token_stream());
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

// ---------- visit (Step 7) ----------
// syn::visit::Visit counting ALL 189 kinds. Kind id is the
// alphabetical position of the visit_* suffix (abi=1 ..
// where_predicate=189); names are the upstream node type
// names (PascalCase). Every method records (kind_id, depth),
// recurses through the default syn::visit::visit_X at depth+1,
// then restores depth. Root (File) is depth 0. Kinds the
// pirbaba side may not emit are NOT pre-filtered here; the
// coordinator reconciles any divergence.
const VISIT_KIND_NAMES: [&str; 189] = [
    "Abi",
    "AngleBracketedGenericArguments",
    "Arm",
    "AssocConst",
    "AssocType",
    "AttrStyle",
    "Attribute",
    "BinOp",
    "Block",
    "BoundLifetimes",
    "CapturedParam",
    "ConstParam",
    "Constraint",
    "Data",
    "DataEnum",
    "DataStruct",
    "DataUnion",
    "DeriveInput",
    "Expr",
    "ExprArray",
    "ExprAssign",
    "ExprAsync",
    "ExprAwait",
    "ExprBinary",
    "ExprBlock",
    "ExprBreak",
    "ExprCall",
    "ExprCast",
    "ExprClosure",
    "ExprConst",
    "ExprContinue",
    "ExprField",
    "ExprForLoop",
    "ExprGroup",
    "ExprIf",
    "ExprIndex",
    "ExprInfer",
    "ExprLet",
    "ExprLit",
    "ExprLoop",
    "ExprMacro",
    "ExprMatch",
    "ExprMethodCall",
    "ExprParen",
    "ExprPath",
    "ExprRange",
    "ExprRawAddr",
    "ExprReference",
    "ExprRepeat",
    "ExprReturn",
    "ExprStruct",
    "ExprTry",
    "ExprTryBlock",
    "ExprTuple",
    "ExprUnary",
    "ExprUnsafe",
    "ExprWhile",
    "ExprYield",
    "Field",
    "FieldPat",
    "FieldValue",
    "Fields",
    "FieldsNamed",
    "FieldsUnnamed",
    "File",
    "FnArg",
    "FnPtrVariadic",
    "ForeignItem",
    "ForeignItemFn",
    "ForeignItemMacro",
    "ForeignItemStatic",
    "ForeignItemType",
    "Frontmatter",
    "GenericArgument",
    "GenericParam",
    "Generics",
    "Ident",
    "ImplItem",
    "ImplItemConst",
    "ImplItemFn",
    "ImplItemMacro",
    "ImplItemType",
    "Index",
    "Item",
    "ItemConst",
    "ItemEnum",
    "ItemExternCrate",
    "ItemFn",
    "ItemForeignMod",
    "ItemImpl",
    "ItemMacro",
    "ItemMod",
    "ItemStatic",
    "ItemStruct",
    "ItemTrait",
    "ItemTraitAlias",
    "ItemType",
    "ItemUnion",
    "ItemUse",
    "Label",
    "Lifetime",
    "LifetimeParam",
    "Lit",
    "LitBool",
    "LitByte",
    "LitByteStr",
    "LitChar",
    "LitCStr",
    "LitFloat",
    "LitInt",
    "LitStr",
    "Local",
    "LocalInit",
    "Macro",
    "MacroDelimiter",
    "Member",
    "Meta",
    "MetaList",
    "MetaNameValue",
    "NamedArg",
    "ParenthesizedGenericArguments",
    "Pat",
    "PatGuard",
    "PatIdent",
    "PatOr",
    "PatParen",
    "PatReference",
    "PatRest",
    "PatSlice",
    "PatStruct",
    "PatTuple",
    "PatTupleStruct",
    "PatType",
    "PatWild",
    "Path",
    "PathArguments",
    "PathSegment",
    "PointerMutability",
    "PreciseCapture",
    "PredicateLifetime",
    "PredicateType",
    "QSelf",
    "RangeLimits",
    "Receiver",
    "ReceiverKind",
    "ReturnType",
    "Safety",
    "Signature",
    "StaticMutability",
    "Stmt",
    "StmtMacro",
    "TokenStream",
    "TraitBound",
    "TraitItem",
    "TraitItemConst",
    "TraitItemFn",
    "TraitItemMacro",
    "TraitItemType",
    "Type",
    "TypeArray",
    "TypeFnPtr",
    "TypeGroup",
    "TypeImplTrait",
    "TypeInfer",
    "TypeMacro",
    "TypeNever",
    "TypeParam",
    "TypeParamBound",
    "TypeParen",
    "TypePath",
    "TypePtr",
    "TypeReference",
    "TypeSlice",
    "TypeTraitObject",
    "TypeTuple",
    "UnOp",
    "UseGlob",
    "UseGroup",
    "UseName",
    "UsePath",
    "UseRename",
    "UseTree",
    "Variadic",
    "Variant",
    "VisRestricted",
    "Visibility",
    "WhereClause",
    "WhereClausePlacement",
    "WherePredicate",
];

struct VisitCounter {
    depth: i64,
    events: Vec<(i64, i64)>,
}

macro_rules! visit_counter_impl {
    ($(($id:expr, $method:ident, $ty:ty)),* $(,)?) => {
        impl<'ast> syn::visit::Visit<'ast> for VisitCounter {
            $(
                fn $method(&mut self, node: &'ast $ty) {
                    self.events.push(($id, self.depth));
                    self.depth += 1;
                    syn::visit::$method(self, node);
                    self.depth -= 1;
                }
            )*
            // syn has no free visit_token_stream recursion
            // function; the trait default is empty (a token
            // stream is a leaf), so record only.
            fn visit_token_stream(&mut self, _node: &'ast proc_macro2::TokenStream) {
                self.events.push((152, self.depth));
            }
        }
    };
}

visit_counter_impl!(
    (1, visit_abi, syn::Abi),
    (2, visit_angle_bracketed_generic_arguments, syn::AngleBracketedGenericArguments),
    (3, visit_arm, syn::Arm),
    (4, visit_assoc_const, syn::AssocConst),
    (5, visit_assoc_type, syn::AssocType),
    (6, visit_attr_style, syn::AttrStyle),
    (7, visit_attribute, syn::Attribute),
    (8, visit_bin_op, syn::BinOp),
    (9, visit_block, syn::Block),
    (10, visit_bound_lifetimes, syn::BoundLifetimes),
    (11, visit_captured_param, syn::CapturedParam),
    (12, visit_const_param, syn::ConstParam),
    (13, visit_constraint, syn::Constraint),
    (14, visit_data, syn::Data),
    (15, visit_data_enum, syn::DataEnum),
    (16, visit_data_struct, syn::DataStruct),
    (17, visit_data_union, syn::DataUnion),
    (18, visit_derive_input, syn::DeriveInput),
    (19, visit_expr, syn::Expr),
    (20, visit_expr_array, syn::ExprArray),
    (21, visit_expr_assign, syn::ExprAssign),
    (22, visit_expr_async, syn::ExprAsync),
    (23, visit_expr_await, syn::ExprAwait),
    (24, visit_expr_binary, syn::ExprBinary),
    (25, visit_expr_block, syn::ExprBlock),
    (26, visit_expr_break, syn::ExprBreak),
    (27, visit_expr_call, syn::ExprCall),
    (28, visit_expr_cast, syn::ExprCast),
    (29, visit_expr_closure, syn::ExprClosure),
    (30, visit_expr_const, syn::ExprConst),
    (31, visit_expr_continue, syn::ExprContinue),
    (32, visit_expr_field, syn::ExprField),
    (33, visit_expr_for_loop, syn::ExprForLoop),
    (34, visit_expr_group, syn::ExprGroup),
    (35, visit_expr_if, syn::ExprIf),
    (36, visit_expr_index, syn::ExprIndex),
    (37, visit_expr_infer, syn::ExprInfer),
    (38, visit_expr_let, syn::ExprLet),
    (39, visit_expr_lit, syn::ExprLit),
    (40, visit_expr_loop, syn::ExprLoop),
    (41, visit_expr_macro, syn::ExprMacro),
    (42, visit_expr_match, syn::ExprMatch),
    (43, visit_expr_method_call, syn::ExprMethodCall),
    (44, visit_expr_paren, syn::ExprParen),
    (45, visit_expr_path, syn::ExprPath),
    (46, visit_expr_range, syn::ExprRange),
    (47, visit_expr_raw_addr, syn::ExprRawAddr),
    (48, visit_expr_reference, syn::ExprReference),
    (49, visit_expr_repeat, syn::ExprRepeat),
    (50, visit_expr_return, syn::ExprReturn),
    (51, visit_expr_struct, syn::ExprStruct),
    (52, visit_expr_try, syn::ExprTry),
    (53, visit_expr_try_block, syn::ExprTryBlock),
    (54, visit_expr_tuple, syn::ExprTuple),
    (55, visit_expr_unary, syn::ExprUnary),
    (56, visit_expr_unsafe, syn::ExprUnsafe),
    (57, visit_expr_while, syn::ExprWhile),
    (58, visit_expr_yield, syn::ExprYield),
    (59, visit_field, syn::Field),
    (60, visit_field_pat, syn::FieldPat),
    (61, visit_field_value, syn::FieldValue),
    (62, visit_fields, syn::Fields),
    (63, visit_fields_named, syn::FieldsNamed),
    (64, visit_fields_unnamed, syn::FieldsUnnamed),
    (65, visit_file, syn::File),
    (66, visit_fn_arg, syn::FnArg),
    (67, visit_fn_ptr_variadic, syn::FnPtrVariadic),
    (68, visit_foreign_item, syn::ForeignItem),
    (69, visit_foreign_item_fn, syn::ForeignItemFn),
    (70, visit_foreign_item_macro, syn::ForeignItemMacro),
    (71, visit_foreign_item_static, syn::ForeignItemStatic),
    (72, visit_foreign_item_type, syn::ForeignItemType),
    (73, visit_frontmatter, syn::Frontmatter),
    (74, visit_generic_argument, syn::GenericArgument),
    (75, visit_generic_param, syn::GenericParam),
    (76, visit_generics, syn::Generics),
    (77, visit_ident, proc_macro2::Ident),
    (78, visit_impl_item, syn::ImplItem),
    (79, visit_impl_item_const, syn::ImplItemConst),
    (80, visit_impl_item_fn, syn::ImplItemFn),
    (81, visit_impl_item_macro, syn::ImplItemMacro),
    (82, visit_impl_item_type, syn::ImplItemType),
    (83, visit_index, syn::Index),
    (84, visit_item, syn::Item),
    (85, visit_item_const, syn::ItemConst),
    (86, visit_item_enum, syn::ItemEnum),
    (87, visit_item_extern_crate, syn::ItemExternCrate),
    (88, visit_item_fn, syn::ItemFn),
    (89, visit_item_foreign_mod, syn::ItemForeignMod),
    (90, visit_item_impl, syn::ItemImpl),
    (91, visit_item_macro, syn::ItemMacro),
    (92, visit_item_mod, syn::ItemMod),
    (93, visit_item_static, syn::ItemStatic),
    (94, visit_item_struct, syn::ItemStruct),
    (95, visit_item_trait, syn::ItemTrait),
    (96, visit_item_trait_alias, syn::ItemTraitAlias),
    (97, visit_item_type, syn::ItemType),
    (98, visit_item_union, syn::ItemUnion),
    (99, visit_item_use, syn::ItemUse),
    (100, visit_label, syn::Label),
    (101, visit_lifetime, syn::Lifetime),
    (102, visit_lifetime_param, syn::LifetimeParam),
    (103, visit_lit, syn::Lit),
    (104, visit_lit_bool, syn::LitBool),
    (105, visit_lit_byte, syn::LitByte),
    (106, visit_lit_byte_str, syn::LitByteStr),
    (107, visit_lit_char, syn::LitChar),
    (108, visit_lit_cstr, syn::LitCStr),
    (109, visit_lit_float, syn::LitFloat),
    (110, visit_lit_int, syn::LitInt),
    (111, visit_lit_str, syn::LitStr),
    (112, visit_local, syn::Local),
    (113, visit_local_init, syn::LocalInit),
    (114, visit_macro, syn::Macro),
    (115, visit_macro_delimiter, syn::MacroDelimiter),
    (116, visit_member, syn::Member),
    (117, visit_meta, syn::Meta),
    (118, visit_meta_list, syn::MetaList),
    (119, visit_meta_name_value, syn::MetaNameValue),
    (120, visit_named_arg, syn::NamedArg),
    (121, visit_parenthesized_generic_arguments, syn::ParenthesizedGenericArguments),
    (122, visit_pat, syn::Pat),
    (123, visit_pat_guard, syn::PatGuard),
    (124, visit_pat_ident, syn::PatIdent),
    (125, visit_pat_or, syn::PatOr),
    (126, visit_pat_paren, syn::PatParen),
    (127, visit_pat_reference, syn::PatReference),
    (128, visit_pat_rest, syn::PatRest),
    (129, visit_pat_slice, syn::PatSlice),
    (130, visit_pat_struct, syn::PatStruct),
    (131, visit_pat_tuple, syn::PatTuple),
    (132, visit_pat_tuple_struct, syn::PatTupleStruct),
    (133, visit_pat_type, syn::PatType),
    (134, visit_pat_wild, syn::PatWild),
    (135, visit_path, syn::Path),
    (136, visit_path_arguments, syn::PathArguments),
    (137, visit_path_segment, syn::PathSegment),
    (138, visit_pointer_mutability, syn::PointerMutability),
    (139, visit_precise_capture, syn::PreciseCapture),
    (140, visit_predicate_lifetime, syn::PredicateLifetime),
    (141, visit_predicate_type, syn::PredicateType),
    (142, visit_qself, syn::QSelf),
    (143, visit_range_limits, syn::RangeLimits),
    (144, visit_receiver, syn::Receiver),
    (145, visit_receiver_kind, syn::ReceiverKind),
    (146, visit_return_type, syn::ReturnType),
    (147, visit_safety, syn::Safety),
    (148, visit_signature, syn::Signature),
    (149, visit_static_mutability, syn::StaticMutability),
    (150, visit_stmt, syn::Stmt),
    (151, visit_stmt_macro, syn::StmtMacro),
    (153, visit_trait_bound, syn::TraitBound),
    (154, visit_trait_item, syn::TraitItem),
    (155, visit_trait_item_const, syn::TraitItemConst),
    (156, visit_trait_item_fn, syn::TraitItemFn),
    (157, visit_trait_item_macro, syn::TraitItemMacro),
    (158, visit_trait_item_type, syn::TraitItemType),
    (159, visit_type, syn::Type),
    (160, visit_type_array, syn::TypeArray),
    (161, visit_type_fn_ptr, syn::TypeFnPtr),
    (162, visit_type_group, syn::TypeGroup),
    (163, visit_type_impl_trait, syn::TypeImplTrait),
    (164, visit_type_infer, syn::TypeInfer),
    (165, visit_type_macro, syn::TypeMacro),
    (166, visit_type_never, syn::TypeNever),
    (167, visit_type_param, syn::TypeParam),
    (168, visit_type_param_bound, syn::TypeParamBound),
    (169, visit_type_paren, syn::TypeParen),
    (170, visit_type_path, syn::TypePath),
    (171, visit_type_ptr, syn::TypePtr),
    (172, visit_type_reference, syn::TypeReference),
    (173, visit_type_slice, syn::TypeSlice),
    (174, visit_type_trait_object, syn::TypeTraitObject),
    (175, visit_type_tuple, syn::TypeTuple),
    (176, visit_un_op, syn::UnOp),
    (177, visit_use_glob, syn::UseGlob),
    (178, visit_use_group, syn::UseGroup),
    (179, visit_use_name, syn::UseName),
    (180, visit_use_path, syn::UsePath),
    (181, visit_use_rename, syn::UseRename),
    (182, visit_use_tree, syn::UseTree),
    (183, visit_variadic, syn::Variadic),
    (184, visit_variant, syn::Variant),
    (185, visit_vis_restricted, syn::VisRestricted),
    (186, visit_visibility, syn::Visibility),
    (187, visit_where_clause, syn::WhereClause),
    (188, visit_where_clause_placement, syn::WhereClausePlacement),
    (189, visit_where_predicate, syn::WherePredicate),
);

// Step 9: visit_mut counter, same kind ids as visit.
// visit_attributes_mut (the one extra VisitMut method)
// recurses without recording: pirbaba-syn's event stream
// has no attributes-vector kind, upstream visit neither.
struct VisitMutCounter {
    depth: i64,
    events: Vec<(i64, i64)>,
}
macro_rules! visit_mut_counter_impl {
    ($(($id:expr, $method:ident, $ty:ty)),* $(,)?) => {
        impl syn::visit_mut::VisitMut for VisitMutCounter {
            $(
                fn $method(&mut self, node: &mut $ty) {
                    self.events.push(($id, self.depth));
                    self.depth += 1;
                    syn::visit_mut::$method(self, node);
                    self.depth -= 1;
                }
            )*
            fn visit_token_stream_mut(&mut self, _node: &mut proc_macro2::TokenStream) {
                self.events.push((152, self.depth));
            }
            fn visit_attributes_mut(&mut self, node: &mut Vec<syn::Attribute>) {
                for attr in node.iter_mut() {
                    self.visit_attribute_mut(attr);
                }
            }
        }
    };
}
visit_mut_counter_impl!(
    (1, visit_abi_mut, syn::Abi),
    (2, visit_angle_bracketed_generic_arguments_mut, syn::AngleBracketedGenericArguments),
    (3, visit_arm_mut, syn::Arm),
    (4, visit_assoc_const_mut, syn::AssocConst),
    (5, visit_assoc_type_mut, syn::AssocType),
    (6, visit_attr_style_mut, syn::AttrStyle),
    (7, visit_attribute_mut, syn::Attribute),
    (8, visit_bin_op_mut, syn::BinOp),
    (9, visit_block_mut, syn::Block),
    (10, visit_bound_lifetimes_mut, syn::BoundLifetimes),
    (11, visit_captured_param_mut, syn::CapturedParam),
    (12, visit_const_param_mut, syn::ConstParam),
    (13, visit_constraint_mut, syn::Constraint),
    (14, visit_data_mut, syn::Data),
    (15, visit_data_enum_mut, syn::DataEnum),
    (16, visit_data_struct_mut, syn::DataStruct),
    (17, visit_data_union_mut, syn::DataUnion),
    (18, visit_derive_input_mut, syn::DeriveInput),
    (19, visit_expr_mut, syn::Expr),
    (20, visit_expr_array_mut, syn::ExprArray),
    (21, visit_expr_assign_mut, syn::ExprAssign),
    (22, visit_expr_async_mut, syn::ExprAsync),
    (23, visit_expr_await_mut, syn::ExprAwait),
    (24, visit_expr_binary_mut, syn::ExprBinary),
    (25, visit_expr_block_mut, syn::ExprBlock),
    (26, visit_expr_break_mut, syn::ExprBreak),
    (27, visit_expr_call_mut, syn::ExprCall),
    (28, visit_expr_cast_mut, syn::ExprCast),
    (29, visit_expr_closure_mut, syn::ExprClosure),
    (30, visit_expr_const_mut, syn::ExprConst),
    (31, visit_expr_continue_mut, syn::ExprContinue),
    (32, visit_expr_field_mut, syn::ExprField),
    (33, visit_expr_for_loop_mut, syn::ExprForLoop),
    (34, visit_expr_group_mut, syn::ExprGroup),
    (35, visit_expr_if_mut, syn::ExprIf),
    (36, visit_expr_index_mut, syn::ExprIndex),
    (37, visit_expr_infer_mut, syn::ExprInfer),
    (38, visit_expr_let_mut, syn::ExprLet),
    (39, visit_expr_lit_mut, syn::ExprLit),
    (40, visit_expr_loop_mut, syn::ExprLoop),
    (41, visit_expr_macro_mut, syn::ExprMacro),
    (42, visit_expr_match_mut, syn::ExprMatch),
    (43, visit_expr_method_call_mut, syn::ExprMethodCall),
    (44, visit_expr_paren_mut, syn::ExprParen),
    (45, visit_expr_path_mut, syn::ExprPath),
    (46, visit_expr_range_mut, syn::ExprRange),
    (47, visit_expr_raw_addr_mut, syn::ExprRawAddr),
    (48, visit_expr_reference_mut, syn::ExprReference),
    (49, visit_expr_repeat_mut, syn::ExprRepeat),
    (50, visit_expr_return_mut, syn::ExprReturn),
    (51, visit_expr_struct_mut, syn::ExprStruct),
    (52, visit_expr_try_mut, syn::ExprTry),
    (53, visit_expr_try_block_mut, syn::ExprTryBlock),
    (54, visit_expr_tuple_mut, syn::ExprTuple),
    (55, visit_expr_unary_mut, syn::ExprUnary),
    (56, visit_expr_unsafe_mut, syn::ExprUnsafe),
    (57, visit_expr_while_mut, syn::ExprWhile),
    (58, visit_expr_yield_mut, syn::ExprYield),
    (59, visit_field_mut, syn::Field),
    (60, visit_field_pat_mut, syn::FieldPat),
    (61, visit_field_value_mut, syn::FieldValue),
    (62, visit_fields_mut, syn::Fields),
    (63, visit_fields_named_mut, syn::FieldsNamed),
    (64, visit_fields_unnamed_mut, syn::FieldsUnnamed),
    (65, visit_file_mut, syn::File),
    (66, visit_fn_arg_mut, syn::FnArg),
    (67, visit_fn_ptr_variadic_mut, syn::FnPtrVariadic),
    (68, visit_foreign_item_mut, syn::ForeignItem),
    (69, visit_foreign_item_fn_mut, syn::ForeignItemFn),
    (70, visit_foreign_item_macro_mut, syn::ForeignItemMacro),
    (71, visit_foreign_item_static_mut, syn::ForeignItemStatic),
    (72, visit_foreign_item_type_mut, syn::ForeignItemType),
    (73, visit_frontmatter_mut, syn::Frontmatter),
    (74, visit_generic_argument_mut, syn::GenericArgument),
    (75, visit_generic_param_mut, syn::GenericParam),
    (76, visit_generics_mut, syn::Generics),
    (77, visit_ident_mut, proc_macro2::Ident),
    (78, visit_impl_item_mut, syn::ImplItem),
    (79, visit_impl_item_const_mut, syn::ImplItemConst),
    (80, visit_impl_item_fn_mut, syn::ImplItemFn),
    (81, visit_impl_item_macro_mut, syn::ImplItemMacro),
    (82, visit_impl_item_type_mut, syn::ImplItemType),
    (83, visit_index_mut, syn::Index),
    (84, visit_item_mut, syn::Item),
    (85, visit_item_const_mut, syn::ItemConst),
    (86, visit_item_enum_mut, syn::ItemEnum),
    (87, visit_item_extern_crate_mut, syn::ItemExternCrate),
    (88, visit_item_fn_mut, syn::ItemFn),
    (89, visit_item_foreign_mod_mut, syn::ItemForeignMod),
    (90, visit_item_impl_mut, syn::ItemImpl),
    (91, visit_item_macro_mut, syn::ItemMacro),
    (92, visit_item_mod_mut, syn::ItemMod),
    (93, visit_item_static_mut, syn::ItemStatic),
    (94, visit_item_struct_mut, syn::ItemStruct),
    (95, visit_item_trait_mut, syn::ItemTrait),
    (96, visit_item_trait_alias_mut, syn::ItemTraitAlias),
    (97, visit_item_type_mut, syn::ItemType),
    (98, visit_item_union_mut, syn::ItemUnion),
    (99, visit_item_use_mut, syn::ItemUse),
    (100, visit_label_mut, syn::Label),
    (101, visit_lifetime_mut, syn::Lifetime),
    (102, visit_lifetime_param_mut, syn::LifetimeParam),
    (103, visit_lit_mut, syn::Lit),
    (104, visit_lit_bool_mut, syn::LitBool),
    (105, visit_lit_byte_mut, syn::LitByte),
    (106, visit_lit_byte_str_mut, syn::LitByteStr),
    (107, visit_lit_char_mut, syn::LitChar),
    (108, visit_lit_cstr_mut, syn::LitCStr),
    (109, visit_lit_float_mut, syn::LitFloat),
    (110, visit_lit_int_mut, syn::LitInt),
    (111, visit_lit_str_mut, syn::LitStr),
    (112, visit_local_mut, syn::Local),
    (113, visit_local_init_mut, syn::LocalInit),
    (114, visit_macro_mut, syn::Macro),
    (115, visit_macro_delimiter_mut, syn::MacroDelimiter),
    (116, visit_member_mut, syn::Member),
    (117, visit_meta_mut, syn::Meta),
    (118, visit_meta_list_mut, syn::MetaList),
    (119, visit_meta_name_value_mut, syn::MetaNameValue),
    (120, visit_named_arg_mut, syn::NamedArg),
    (121, visit_parenthesized_generic_arguments_mut, syn::ParenthesizedGenericArguments),
    (122, visit_pat_mut, syn::Pat),
    (123, visit_pat_guard_mut, syn::PatGuard),
    (124, visit_pat_ident_mut, syn::PatIdent),
    (125, visit_pat_or_mut, syn::PatOr),
    (126, visit_pat_paren_mut, syn::PatParen),
    (127, visit_pat_reference_mut, syn::PatReference),
    (128, visit_pat_rest_mut, syn::PatRest),
    (129, visit_pat_slice_mut, syn::PatSlice),
    (130, visit_pat_struct_mut, syn::PatStruct),
    (131, visit_pat_tuple_mut, syn::PatTuple),
    (132, visit_pat_tuple_struct_mut, syn::PatTupleStruct),
    (133, visit_pat_type_mut, syn::PatType),
    (134, visit_pat_wild_mut, syn::PatWild),
    (135, visit_path_mut, syn::Path),
    (136, visit_path_arguments_mut, syn::PathArguments),
    (137, visit_path_segment_mut, syn::PathSegment),
    (138, visit_pointer_mutability_mut, syn::PointerMutability),
    (139, visit_precise_capture_mut, syn::PreciseCapture),
    (140, visit_predicate_lifetime_mut, syn::PredicateLifetime),
    (141, visit_predicate_type_mut, syn::PredicateType),
    (142, visit_qself_mut, syn::QSelf),
    (143, visit_range_limits_mut, syn::RangeLimits),
    (144, visit_receiver_mut, syn::Receiver),
    (145, visit_receiver_kind_mut, syn::ReceiverKind),
    (146, visit_return_type_mut, syn::ReturnType),
    (147, visit_safety_mut, syn::Safety),
    (148, visit_signature_mut, syn::Signature),
    (149, visit_static_mutability_mut, syn::StaticMutability),
    (150, visit_stmt_mut, syn::Stmt),
    (151, visit_stmt_macro_mut, syn::StmtMacro),
    (153, visit_trait_bound_mut, syn::TraitBound),
    (154, visit_trait_item_mut, syn::TraitItem),
    (155, visit_trait_item_const_mut, syn::TraitItemConst),
    (156, visit_trait_item_fn_mut, syn::TraitItemFn),
    (157, visit_trait_item_macro_mut, syn::TraitItemMacro),
    (158, visit_trait_item_type_mut, syn::TraitItemType),
    (159, visit_type_mut, syn::Type),
    (160, visit_type_array_mut, syn::TypeArray),
    (161, visit_type_fn_ptr_mut, syn::TypeFnPtr),
    (162, visit_type_group_mut, syn::TypeGroup),
    (163, visit_type_impl_trait_mut, syn::TypeImplTrait),
    (164, visit_type_infer_mut, syn::TypeInfer),
    (165, visit_type_macro_mut, syn::TypeMacro),
    (166, visit_type_never_mut, syn::TypeNever),
    (167, visit_type_param_mut, syn::TypeParam),
    (168, visit_type_param_bound_mut, syn::TypeParamBound),
    (169, visit_type_paren_mut, syn::TypeParen),
    (170, visit_type_path_mut, syn::TypePath),
    (171, visit_type_ptr_mut, syn::TypePtr),
    (172, visit_type_reference_mut, syn::TypeReference),
    (173, visit_type_slice_mut, syn::TypeSlice),
    (174, visit_type_trait_object_mut, syn::TypeTraitObject),
    (175, visit_type_tuple_mut, syn::TypeTuple),
    (176, visit_un_op_mut, syn::UnOp),
    (177, visit_use_glob_mut, syn::UseGlob),
    (178, visit_use_group_mut, syn::UseGroup),
    (179, visit_use_name_mut, syn::UseName),
    (180, visit_use_path_mut, syn::UsePath),
    (181, visit_use_rename_mut, syn::UseRename),
    (182, visit_use_tree_mut, syn::UseTree),
    (183, visit_variadic_mut, syn::Variadic),
    (184, visit_variant_mut, syn::Variant),
    (185, visit_vis_restricted_mut, syn::VisRestricted),
    (186, visit_visibility_mut, syn::Visibility),
    (187, visit_where_clause_mut, syn::WhereClause),
    (188, visit_where_clause_placement_mut, syn::WhereClausePlacement),
    (189, visit_where_predicate_mut, syn::WherePredicate),
);
fn dump_visit_mut(out: &mut Out, file: &mut File) {
    use syn::visit_mut::VisitMut as _;
    let mut counter = VisitMutCounter {
        depth: 0,
        events: Vec::new(),
    };
    counter.visit_file_mut(file);
    out.line(0, &format!("VISITMUT total={}", counter.events.len()));
    let mut counts = [0i64; 190];
    for (kind, _depth) in &counter.events {
        counts[*kind as usize] += 1;
    }
    for kind in 1..=189i64 {
        let count = counts[kind as usize];
        if count > 0 {
            out.line(
                0,
                &format!(
                    "VISITMUTCOUNT {} {}",
                    VISIT_KIND_NAMES[(kind - 1) as usize],
                    count
                ),
            );
        }
    }
    let mut hash: i64 = 0;
    for (kind, depth) in &counter.events {
        hash = (hash * 131 + kind * 17 + depth) % 1_000_000_007;
    }
    out.line(0, &format!("VISITMUTHASH {}", hash));
}

fn dump_visit(out: &mut Out, file: &File) {
    use syn::visit::Visit as _;
    let mut counter = VisitCounter {
        depth: 0,
        events: Vec::new(),
    };
    counter.visit_file(file);
    out.line(0, &format!("VISIT total={}", counter.events.len()));
    let mut counts = [0i64; 190];
    for (kind, _depth) in &counter.events {
        counts[*kind as usize] += 1;
    }
    for kind in 1..=189i64 {
        let count = counts[kind as usize];
        if count > 0 {
            out.line(
                0,
                &format!(
                    "VISITCOUNT {} {}",
                    VISIT_KIND_NAMES[(kind - 1) as usize],
                    count
                ),
            );
        }
    }
    let mut hash: i64 = 0;
    for (kind, depth) in &counter.events {
        hash = (hash * 131 + kind * 17 + depth) % 1_000_000_007;
    }
    out.line(0, &format!("VISITHASH {}", hash));
}

// ---------- main ----------


// ---------- Step 11: parse_quote / custom token cases ----------
// Mirrors tools/dump/dump_quote.prr line for line. Real
// syn parse_quote! panics on parse failure; the harness
// catches the panic and reports the same `err` line the
// Pirbaba side reports from its SynError (documented
// deviation: error value, never panic).

mod kw {
    syn::custom_keyword!(whatever);
    syn::custom_keyword!(bool);
    syn::custom_keyword!(str);
}
syn::custom_punctuation!(LeftRightArrow, <=>);
syn::custom_punctuation!(PathSeparator, </>);
syn::custom_punctuation!(DoublePercent, %%);
syn::custom_punctuation!(ColonColon, ::);

fn qline<T: ToTokens>(out: &mut String, id: &str, label: &str, f: impl FnOnce() -> T) {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(node) => {
            let _ = writeln!(out, "QUOTE {} ok {} {}", id, label, node.to_token_stream());
        }
        Err(_) => {
            let _ = writeln!(out, "QUOTE {} err", id);
        }
    }
}

fn cline(
    out: &mut String,
    id: &str,
    src: &str,
    f: impl Fn(syn::parse::ParseStream) -> syn::Result<String>,
) {
    let parser = syn::parse::Parser::parse_str(f, src);
    match parser {
        Ok(rest) => {
            let _ = writeln!(out, "CUSTOM {} ok {}", id, rest);
        }
        Err(err) => {
            let _ = writeln!(out, "CUSTOM {} err {}", id, err);
        }
    }
}

fn quote_cases() -> String {
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = String::new();
    let span = proc_macro2::Span::call_site();
    qline(&mut out, "stmt-let", "stmt", || {
        let name = Ident::new("total", span);
        let ty: Type = syn::parse_quote!(Vec<i32>);
        let value: Expr = syn::parse_quote!(vec![1, 2]);
        let stmt: Stmt = syn::parse_quote! { let #name: #ty = #value; };
        stmt
    });
    qline(&mut out, "expr-call", "expr", || {
        let name = Ident::new("sum", span);
        let args: Vec<Expr> = vec![
            syn::parse_quote!(a + 1),
            syn::parse_quote!(b),
            syn::parse_quote!(3),
        ];
        let expr: Expr = syn::parse_quote! { #name(#(#args),*) };
        expr
    });
    qline(&mut out, "item-struct", "item", || {
        let name = Ident::new("Pair", span);
        let fields: Vec<TokenStream> = vec![
            quote::quote!(pub x: i32),
            quote::quote!(y: bool),
        ];
        let item: Item = syn::parse_quote! { struct #name { #(#fields),* } };
        item
    });
    qline(&mut out, "derive", "derive", || {
        let derives: Vec<Path> = vec![
            syn::parse_quote!(Debug),
            syn::parse_quote!(serde::Serialize),
        ];
        let name = Ident::new("Cfg", span);
        let input: DeriveInput = syn::parse_quote! {
            #[derive(#(#derives),*)]
            pub struct #name;
        };
        input
    });
    qline(&mut out, "type-map", "type", || {
        let key: Type = syn::parse_quote!(String);
        let value: Type = syn::parse_quote!(&'a [u8]);
        let ty: Type = syn::parse_quote! { HashMap<#key, Vec<#value>> };
        ty
    });
    qline(&mut out, "pat-some", "pat", || {
        let first = Ident::new("x", span);
        let second = Ident::new("y", span);
        let pat: Pat = syn::parse_quote! { Some((#first, #second)) };
        pat
    });
    qline(&mut out, "path-qself", "path", || {
        let ty: Type = syn::parse_quote!(T);
        let tr: Path = syn::parse_quote!(std::fmt::Debug);
        let path: Path = syn::parse_quote! { <#ty as #tr>::Output };
        path
    });
    qline(&mut out, "generics-params", "generics", || {
        let params: Vec<GenericParam> = vec![
            syn::parse_quote!(T: Clone),
            syn::parse_quote!(U),
        ];
        let generics: Generics = syn::parse_quote! { <#(#params),*> };
        generics
    });
    qline(&mut out, "bound-heapsize", "bound", || {
        let bound: TypeParamBound = syn::parse_quote!(::heapsize::HeapSize);
        bound
    });
    qline(&mut out, "meta-cfgattr", "meta", || {
        let feat = LitStr::new("serde", span);
        let meta: Meta = syn::parse_quote! { cfg_attr(feature = #feat, derive(Debug)) };
        meta
    });
    qline(&mut out, "lit-hex", "lit", || {
        let value: Lit = syn::parse_quote!(0xFFu8);
        let lit: Lit = syn::parse_quote! { #value };
        lit
    });
    qline(&mut out, "attribute-derive", "attribute", || {
        let derives: Vec<Path> = vec![
            syn::parse_quote!(Debug),
            syn::parse_quote!(Clone),
        ];
        let attr: Attribute = syn::parse_quote! { #[derive(#(#derives),*)] };
        attr
    });
    qline(&mut out, "block-stmts", "block", || {
        let one: Expr = syn::parse_quote!(1);
        let two: Expr = syn::parse_quote!(2);
        let block: Block = syn::parse_quote! { { let a = #one; let b = #two; a + b } };
        block
    });
    qline(&mut out, "use-tree", "usetree", || {
        let names: Vec<Ident> = vec![
            Ident::new("HashMap", span),
            Ident::new("BTreeMap", span),
        ];
        let tree: UseTree = syn::parse_quote! { std::collections::{#(#names),*} };
        tree
    });
    qline(&mut out, "file-items", "file", || {
        let items: Vec<Item> = vec![
            syn::parse_quote! { struct A; },
            syn::parse_quote! { fn f() { 1; } },
        ];
        let file: File = syn::parse_quote! { #(#items)* };
        file
    });
    qline(&mut out, "type-tuple-plus", "type", || {
        let tys: Vec<Type> = vec![syn::parse_quote!(i32), syn::parse_quote!(bool)];
        let ty: Type = syn::parse_quote! { (#(#tys),*) };
        ty
    });
    qline(&mut out, "expr-optional-one", "expr", || {
        let maybe: Option<Expr> = Some(syn::parse_quote!(x));
        let expr: Expr = syn::parse_quote! { #maybe };
        expr
    });
    qline(&mut out, "expr-optional-zero", "expr", || {
        let maybe: Option<Expr> = None;
        let expr: Expr = syn::parse_quote! { #maybe };
        expr
    });
    qline(&mut out, "expr-trailing", "expr", || {
        let expr: Expr = syn::parse_quote! { a b };
        expr
    });
    qline(&mut out, "item-two", "item", || {
        let item: Item = syn::parse_quote! { struct A; struct B; };
        item
    });
    qline(&mut out, "item-scalar-repeated", "item", || {
        let name = Ident::new("Point", span);
        let fields: Vec<Ident> = vec![Ident::new("x", span), Ident::new("y", span)];
        let ty: Type = syn::parse_quote!(i32);
        let item: Item = syn::parse_quote! { struct #name { #(#fields: #ty),* } };
        item
    });
    qline(&mut out, "expr-rep-star-empty", "expr", || {
        let args: Vec<Expr> = Vec::new();
        let expr: Expr = syn::parse_quote! { f(#(#args),*) };
        expr
    });
    cline(&mut out, "kw-whatever", "whatever = true", |input| {
        input.parse::<kw::whatever>()?;
        input.parse::<Token![=]>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "kw-prefix", "whateverx = 1", |input| {
        input.parse::<kw::whatever>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "kw-bool-value", "bool = true", |input| {
        input.parse::<kw::bool>()?;
        input.parse::<Token![=]>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "punct-arrow", "a <=> b", |input| {
        input.parse::<Ident>()?;
        input.parse::<LeftRightArrow>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "punct-spaced", "a < = > b", |input| {
        input.parse::<Ident>()?;
        input.parse::<LeftRightArrow>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "punct-partial", "%%= x", |input| {
        input.parse::<DoublePercent>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "punct-sep", "a::b </> c::d", |input| {
        input.parse::<Ident>()?;
        input.parse::<Token![::]>()?;
        input.parse::<Ident>()?;
        input.parse::<PathSeparator>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    cline(&mut out, "punct-colon", "::std", |input| {
        input.parse::<ColonColon>()?;
        let rest: TokenStream = input.parse()?;
        Ok(rest.to_string())
    });
    out
}


// Step 12 per-node hook differential cases: real syn
// Visit / VisitMut / Fold impls overriding selected
// per-node methods. The Pirbaba dump prints the same lines
// from the SynHooks registry; scripts/hook_compare.sh diffs
// them byte for byte. Result text is space-stripped on both
// sides (token spacing normalization, docs/DIFF.md).
fn hook_strip(s: String) -> String {
    s.chars().filter(|c| *c != ' ').collect()
}

fn hook_cases() -> String {
    let mut out = String::new();
    // visit: count expr_binary + item_fn
    {
        #[derive(Default)]
        struct V {
            binary: usize,
            item_fn: usize,
        }
        impl<'ast> visit::Visit<'ast> for V {
            fn visit_expr_binary(&mut self, node: &'ast ExprBinary) {
                self.binary += 1;
                visit::visit_expr_binary(self, node);
            }
            fn visit_item_fn(&mut self, node: &'ast ItemFn) {
                self.item_fn += 1;
                visit::visit_item_fn(self, node);
            }
        }
        let file: File = syn::parse_str("fn f() { x + 1 } fn g() { y * 2 }").unwrap();
        let mut v = V::default();
        visit::Visit::visit_file(&mut v, &file);
        let _ = writeln!(out, "HOOK visit-binary-count {}", v.binary);
        let _ = writeln!(out, "HOOK visit-item-fn-count {}", v.item_fn);
    }
    // visit: skip expr subtree, count remaining idents
    {
        #[derive(Default)]
        struct V {
            ident: usize,
        }
        impl<'ast> visit::Visit<'ast> for V {
            fn visit_expr(&mut self, _node: &'ast Expr) {}
            fn visit_ident(&mut self, _node: &'ast Ident) {
                self.ident += 1;
            }
        }
        let file: File = syn::parse_str("fn f() { x + 1 } fn g() { y }").unwrap();
        let mut v = V::default();
        visit::Visit::visit_file(&mut v, &file);
        let _ = writeln!(out, "HOOK visit-ident-skip-expr {}", v.ident);
    }
    // visit: attribute + meta_list counts
    {
        #[derive(Default)]
        struct V {
            attribute: usize,
            meta_list: usize,
        }
        impl<'ast> visit::Visit<'ast> for V {
            fn visit_attribute(&mut self, node: &'ast Attribute) {
                self.attribute += 1;
                visit::visit_attribute(self, node);
            }
            fn visit_meta_list(&mut self, node: &'ast MetaList) {
                self.meta_list += 1;
                visit::visit_meta_list(self, node);
            }
        }
        let file: File = syn::parse_str("#[derive(Debug, Clone)] struct S;").unwrap();
        let mut v = V::default();
        visit::Visit::visit_file(&mut v, &file);
        let _ = writeln!(out, "HOOK visit-attribute-count {}", v.attribute);
        let _ = writeln!(out, "HOOK visit-meta-list-count {}", v.meta_list);
    }
    // visit: lifetime count
    {
        #[derive(Default)]
        struct V {
            lifetime: usize,
        }
        impl<'ast> visit::Visit<'ast> for V {
            fn visit_lifetime(&mut self, _node: &'ast Lifetime) {
                self.lifetime += 1;
            }
        }
        let file: File = syn::parse_str("fn f<'a>(x: &'a str) -> &'a str { x }").unwrap();
        let mut v = V::default();
        visit::Visit::visit_file(&mut v, &file);
        let _ = writeln!(out, "HOOK visit-lifetime-count {}", v.lifetime);
    }
    // visit: nested binary, recurse vs skip
    {
        #[derive(Default)]
        struct VR {
            binary: usize,
        }
        impl<'ast> visit::Visit<'ast> for VR {
            fn visit_expr_binary(&mut self, node: &'ast ExprBinary) {
                self.binary += 1;
                visit::visit_expr_binary(self, node);
            }
        }
        #[derive(Default)]
        struct VS {
            binary: usize,
        }
        impl<'ast> visit::Visit<'ast> for VS {
            fn visit_expr_binary(&mut self, _node: &'ast ExprBinary) {
                self.binary += 1;
            }
        }
        let expr: Expr = syn::parse_str("a + b * c").unwrap();
        let mut vr = VR::default();
        visit::Visit::visit_expr(&mut vr, &expr);
        let _ = writeln!(out, "HOOK visit-binary-nested {}", vr.binary);
        let mut vs = VS::default();
        visit::Visit::visit_expr(&mut vs, &expr);
        let _ = writeln!(out, "HOOK visit-binary-skip-nested {}", vs.binary);
    }
    // visit_mut: ident rename
    {
        struct M;
        impl visit_mut::VisitMut for M {
            fn visit_ident_mut(&mut self, node: &mut Ident) {
                if node == "x" {
                    *node = Ident::new("y", node.span());
                }
            }
        }
        let mut expr: Expr = syn::parse_str("x + x * 2").unwrap();
        visit_mut::VisitMut::visit_expr_mut(&mut M, &mut expr);
        let _ = writeln!(out, "HOOK mut-ident-rename {}", hook_strip(expr.to_token_stream().to_string()));
    }
    // visit_mut: attributes clear
    {
        struct M;
        impl visit_mut::VisitMut for M {
            fn visit_attributes_mut(&mut self, node: &mut Vec<Attribute>) {
                node.clear();
            }
        }
        let mut file: File = syn::parse_str("#[inline] fn f() {}").unwrap();
        visit_mut::VisitMut::visit_file_mut(&mut M, &mut file);
        let _ = writeln!(out, "HOOK mut-attributes-remove {}", hook_strip(file.to_token_stream().to_string()));
    }
    // visit_mut: expr_binary replace
    {
        struct M;
        impl visit_mut::VisitMut for M {
            fn visit_expr_binary_mut(&mut self, node: &mut ExprBinary) {
                let _ = node;
            }
            fn visit_expr_mut(&mut self, node: &mut Expr) {
                if matches!(node, Expr::Binary(_)) {
                    *node = syn::parse_quote!(z);
                    return;
                }
                visit_mut::visit_expr_mut(self, node);
            }
        }
        let mut file: File = syn::parse_str("fn f() -> i32 { a + b }").unwrap();
        visit_mut::VisitMut::visit_file_mut(&mut M, &mut file);
        let _ = writeln!(out, "HOOK mut-binary-replace {}", hook_strip(file.to_token_stream().to_string()));
    }
    // visit_mut: lifetime rename
    {
        struct M;
        impl visit_mut::VisitMut for M {
            fn visit_lifetime_mut(&mut self, node: &mut Lifetime) {
                if node.ident == "a" {
                    node.ident = Ident::new("b", node.ident.span());
                }
            }
        }
        let mut ty: Type = syn::parse_str("&'a str").unwrap();
        visit_mut::VisitMut::visit_type_mut(&mut M, &mut ty);
        let _ = writeln!(out, "HOOK mut-lifetime-rename {}", hook_strip(ty.to_token_stream().to_string()));
    }
    // fold: lit_int transform
    {
        struct F;
        impl fold::Fold for F {
            fn fold_lit_int(&mut self, _node: LitInt) -> LitInt {
                syn::parse_quote!(42)
            }
        }
        let expr: Expr = syn::parse_str("x * 2 + 3").unwrap();
        let folded = fold::Fold::fold_expr(&mut F, expr);
        let _ = writeln!(out, "HOOK fold-lit-int {}", hook_strip(folded.to_token_stream().to_string()));
    }
    // fold: expr_call transform
    {
        struct F;
        impl fold::Fold for F {
            fn fold_expr_call(&mut self, _node: ExprCall) -> ExprCall {
                syn::parse_quote!(g())
            }
        }
        let expr: Expr = syn::parse_str("f(x) + y").unwrap();
        let folded = fold::Fold::fold_expr(&mut F, expr);
        let _ = writeln!(out, "HOOK fold-expr-call {}", hook_strip(folded.to_token_stream().to_string()));
    }
    // fold: ident rename in type
    {
        struct F;
        impl fold::Fold for F {
            fn fold_ident(&mut self, node: Ident) -> Ident {
                if node == "x" {
                    Ident::new("y", node.span())
                } else {
                    node
                }
            }
        }
        let ty: Type = syn::parse_str("Vec<x>").unwrap();
        let folded = fold::Fold::fold_type(&mut F, ty);
        let _ = writeln!(out, "HOOK fold-ident-rename {}", hook_strip(folded.to_token_stream().to_string()));
    }
    // fold: attributes clear
    {
        struct F;
        impl fold::Fold for F {
            fn fold_attributes(&mut self, _node: Vec<Attribute>) -> Vec<Attribute> {
                Vec::new()
            }
        }
        let file: File = syn::parse_str("#[inline] fn f() {}").unwrap();
        let folded = fold::Fold::fold_file(&mut F, file);
        let _ = writeln!(out, "HOOK fold-attributes-remove {}", hook_strip(folded.to_token_stream().to_string()));
    }
    out
}


// ---------- Step 14 differential cases ----------
// Mirror of tools/dump/dump_step14.prr: canonical print
// vs quote::ToTokens with token-leaf normalization,
// roundtrip, node attr retention, clone/eq/hash
// relations, float bits, XID accept/reject.

fn s14_doc_leaf(trees: &[TokenTree], i: usize) -> Option<(String, usize)> {
    // #[doc = "..."] / #![doc = "..."] -> DOC<inner>:<body>
    let is_punct = |t: &TokenTree, c: char| matches!(t, TokenTree::Punct(p) if p.as_char() == c);
    if !is_punct(trees.get(i)?, '#') {
        return None;
    }
    let mut j = i + 1;
    let mut inner = 0;
    if trees.get(j).map(|t| is_punct(t, '!')).unwrap_or(false) {
        inner = 1;
        j += 1;
    }
    if let Some(TokenTree::Group(g)) = trees.get(j) {
        if g.delimiter() != Delimiter::Bracket {
            return None;
        }
        let inner_trees: Vec<TokenTree> = g.stream().into_iter().collect();
        if inner_trees.len() == 3 {
            if let (TokenTree::Ident(id), TokenTree::Literal(lit)) =
                (&inner_trees[0], &inner_trees[2])
            {
                if id == "doc" && is_punct(&inner_trees[1], '=') {
                    if let Ok(ls) = syn::parse_str::<LitStr>(&lit.to_string()) {
                        let v = ls.value();
                        let body = v.strip_prefix(' ').unwrap_or(&v);
                        return Some((format!("DOC{}:{}", inner, body), j + 1));
                    }
                }
            }
        }
    }
    None
}

fn s14_leaves(ts: &TokenStream, leaves: &mut Vec<String>) {
    let trees: Vec<TokenTree> = ts.clone().into_iter().collect();
    let mut i = 0;
    while i < trees.len() {
        if let Some((leaf, next)) = s14_doc_leaf(&trees, i) {
            leaves.push(leaf);
            i = next;
            continue;
        }
        match &trees[i] {
            TokenTree::Ident(id) => leaves.push(id.to_string()),
            TokenTree::Punct(p) => {
                if p.as_char() == '\'' {
                    if let Some(TokenTree::Ident(id)) = trees.get(i + 1) {
                        leaves.push(format!("'{}", id));
                        i += 2;
                        continue;
                    }
                }
                leaves.push(p.as_char().to_string());
            }
            TokenTree::Literal(lit) => leaves.push(lit.to_string()),
            TokenTree::Group(g) => {
                let (open, close) = match g.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::None => ("", ""),
                };
                if !open.is_empty() {
                    leaves.push(open.to_string());
                }
                s14_leaves(&g.stream(), leaves);
                if !close.is_empty() {
                    leaves.push(close.to_string());
                }
            }
        }
        i += 1;
    }
}

fn s14_normalize(ts: &TokenStream) -> String {
    let mut leaves = Vec::new();
    s14_leaves(ts, &mut leaves);
    let mut kept: Vec<&str> = Vec::new();
    for (i, leaf) in leaves.iter().enumerate() {
        if leaf == "," {
            if let Some(next) = leaves.get(i + 1) {
                if next == ")" || next == "]" || next == "}" || next == ">" {
                    continue;
                }
            }
        }
        kept.push(leaf);
    }
    kept.join(" ")
}

fn s14_print_case(out: &mut String, name: &str, src: &str) {
    match syn::parse_file(src) {
        Err(_) => {
            let _ = writeln!(out, "PRINT {} err", name);
            let _ = writeln!(out, "ROUNDTRIP {} err", name);
        }
        Ok(file) => {
            let printed = file.to_token_stream();
            let _ = writeln!(out, "PRINT {} {}", name, s14_normalize(&printed));
            match syn::parse_file(&printed.to_string()) {
                Err(_) => {
                    let _ = writeln!(out, "ROUNDTRIP {} err", name);
                }
                Ok(file2) => {
                    let norm2 = s14_normalize(&file2.to_token_stream());
                    let ok = if norm2 == s14_normalize(&printed) {
                        "ok"
                    } else {
                        "FAIL"
                    };
                    let _ = writeln!(out, "ROUNDTRIP {} {}", name, ok);
                }
            }
        }
    }
}

fn s14_attr_line(out: &mut String, name: &str, attrs: &[Attribute]) {
    if attrs.is_empty() {
        let _ = writeln!(out, "ATTR {} count=0 kind=0 path=- text=-", name);
        return;
    }
    let meta = &attrs[0].meta;
    let (kind, path) = match meta {
        Meta::Path(p) => (1, p),
        Meta::List(l) => (2, &l.path),
        Meta::NameValue(nv) => (3, &nv.path),
    };
    let path_text = path
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect::<Vec<_>>()
        .join("::");
    let _ = writeln!(
        out,
        "ATTR {} count={} kind={} path={} text={}",
        name,
        attrs.len(),
        kind,
        path_text,
        s14_normalize(&meta.to_token_stream())
    );
}

fn s14_eq_case(out: &mut String, name: &str, a: &str, b: &str) {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let fa = syn::parse_file(a).unwrap();
    let fb = syn::parse_file(b).unwrap();
    let hash = |f: &File| {
        let mut h = DefaultHasher::new();
        f.hash(&mut h);
        h.finish()
    };
    let _ = writeln!(
        out,
        "EQ {} eq={} hash_eq={} clone_eq={}",
        name,
        b01(fa == fb),
        b01(hash(&fa) == hash(&fb)),
        b01(fa == fa.clone())
    );
}

fn s14_float_case(out: &mut String, repr: &str) {
    let clean: String = repr.chars().filter(|c| *c != '_').collect();
    let v64: f64 = clean.parse().unwrap();
    let v32: f32 = clean.parse().unwrap();
    let _ = writeln!(out, "FLOAT64 {} {:016x}", repr, v64.to_bits());
    let _ = writeln!(out, "FLOAT32 {} {:08x}", repr, v32.to_bits());
}

fn s14_float_fuzz(out: &mut String, count: usize, exp_lo: i64, exp_span: i64, tag: &str) {
    let mut state: i64 = 20261223;
    let mut lcg = move || {
        state = (state * 1103515245 + 12345) % 2147483648;
        state
    };
    for _ in 0..count {
        let ndig = 1 + (lcg() % 40);
        let first = 1 + (lcg() % 9);
        let mut repr = format!("{}.", first);
        for _ in 1..ndig {
            repr.push_str(&(lcg() % 10).to_string());
        }
        let expv = exp_lo + (lcg() % exp_span);
        repr.push_str(&format!("e{}", expv));
        if exp_span > 100 {
            let v: f64 = repr.parse().unwrap();
            let _ = writeln!(out, "{} {} {:016x}", tag, repr, v.to_bits());
        } else {
            let v: f32 = repr.parse().unwrap();
            let _ = writeln!(out, "{} {} {:08x}", tag, repr, v.to_bits());
        }
    }
}

fn s14_xid_case(out: &mut String, cp: u32) {
    let ch = char::from_u32(cp).unwrap();
    let one = ch.to_string();
    let two = format!("a{}", ch);
    let ident_ok = syn::parse_str::<Ident>(&one).is_ok();
    let cont_ok = syn::parse_str::<Ident>(&two).is_ok();
    // "_" is a valid Rust ident token shape but not an
    // Ident and not XID_Start; XID_Continue includes it.
    let (start, cont, ident) = if cp == 95 {
        (0, 1, 1)
    } else {
        (b01(ident_ok), b01(cont_ok), b01(ident_ok))
    };
    let _ = writeln!(
        out,
        "XID {:06x} start={} cont={} ident={} cont_ident={}",
        cp,
        start,
        cont,
        ident,
        b01(cont_ok)
    );
}

fn step14_cases() -> String {
    let mut out = String::new();
    out.push_str("STEP14\n");
    let print_cases: &[(&str, &str)] = &[
        ("use", "pub use std::collections::{HashMap, BTreeMap as Map}; use ::std::io::*;"),
        ("fn-simple", "pub fn add(a: i32, b: i32) -> i32 { a + b }"),
        ("fn-generics-where", "fn f<'a, T: Clone + Debug, const N: usize>(x: &'a [T; N]) -> T where T: Default { todo!() }"),
        ("fn-modifiers", "pub const async unsafe extern \"C\" fn run(x: *const u8) -> i32 { 0 }"),
        ("struct-named", "#[derive(Debug, Clone)] pub struct Point<T> { pub x: T, #[serde(skip)] y: T }"),
        ("struct-tuple-where", "struct Pair<T>(pub T, String) where T: Clone;"),
        ("struct-unit", "pub struct Unit;"),
        ("enum-variants", "pub enum Shape { Circle(f64), Rect { w: f64, h: f64 }, None = 3, }"),
        ("union", "union U { a: u32, b: f32 }"),
        ("impl-trait", "impl<T: Clone> Draw for Point<T> where T: Debug { fn draw(&self) {} const NAME: &'static str = \"p\"; type Out = (); }"),
        ("impl-inherent-negative", "impl Point<i32> { pub fn new(x: i32) -> Self { todo!() } } impl !Send for Point<i32> {}"),
        ("trait-bounds", "pub unsafe trait Draw: Debug + Send where Self: Sized { fn draw(&self); const NAME: &'static str; type Out; }"),
        ("trait-alias", "trait Iter = Iterator<Item = u8> + Clone;"),
        ("const-static", "pub const MAX: usize = 10; static mut COUNT: i64 = 0; const _: u8 = 1;"),
        ("type-alias", "pub type Map<K, V> = HashMap<K, V>; type G<'a, T> where T: 'a = &'a T;"),
        ("mod-inline-inner", "pub mod inner { #![allow(dead_code)] pub fn f() {} struct Hidden; }"),
        ("mod-decl-unsafe", "mod decl; pub unsafe mod raw { pub fn g() {} }"),
        ("macro-rules", "macro_rules! m { () => {}; ($x:expr) => { $x } }"),
        ("macro-invocation", "println!(\"hi {}\", 1); vec![1, 2, 3];"),
        ("extern-crate", "extern crate alloc; pub extern crate serde as sd;"),
        ("foreign-mod", "extern \"C\" { fn puts(s: *const u8) -> i32; static ERRNO: i32; }"),
        ("verbatim-macro-decl", "pub macro m($x:expr) { $x }"),
        ("file-inner-doc", "#![allow(unused)]\n//! crate docs\n/// A point.\npub struct S;"),
        ("attrs-everywhere", "fn f(#[cfg(x)] a: i32) -> i32 { #[cfg(y)] let b = match a { #[cfg(z)] 0 => 1, _ => 2 }; b }"),
        ("assoc-gat", "trait Lending { type Item<'a> where Self: 'a; fn next<'a>(&'a mut self) -> Self::Item<'a>; }"),
        ("default-methods", "trait T { default fn f() {} } impl T for S { default type Out = u8; } struct S;"),
        ("vis-restricted", "pub(crate) fn f() {} pub(super) struct S { pub(in crate::a) x: i32 }"),
        ("fn-no-body", "trait T { fn f(&self, x: i32) -> bool; }"),
        ("generic-defaults", "struct S<T = u8, const N: usize = 3> { x: [T; N] }"),
        ("where-predicates", "fn f<T, U>(t: T) where T: Into<U>, U: Clone, for<'a> &'a T: Debug {}"),
    ];
    for (name, src) in print_cases {
        s14_print_case(&mut out, name, src);
    }
    // attr retention
    let e1: Expr = syn::parse_str("#[cfg(x)] { 1 }").unwrap();
    if let Expr::Block(b) = &e1 {
        s14_attr_line(&mut out, "expr", &b.attrs);
    }
    // Upstream Pat::parse_single rejects leading attrs and
    // source parsing leaves PatTupleStruct.attrs empty
    // (pirbaba-syn syn_parse_pat retains them: permissive
    // deviation). Parse outer attrs + pat and assign, so
    // the compared meta extraction is still upstream's.
    let p1: Pat = syn::parse::Parser::parse_str(
        |input: syn::parse::ParseStream| {
            let attrs = input.call(Attribute::parse_outer)?;
            let mut pat = Pat::parse_single(input)?;
            if let Pat::TupleStruct(ts) = &mut pat {
                ts.attrs = attrs;
            }
            Ok(pat)
        },
        "#[cfg(x)] Some(y)",
    )
    .unwrap();
    if let Pat::TupleStruct(ts) = &p1 {
        s14_attr_line(&mut out, "pat", &ts.attrs);
    }
    // Type::parse also rejects leading attrs upstream
    // (attrs arrive via containing contexts); assign like pat.
    let t1: Type = syn::parse::Parser::parse_str(
        |input: syn::parse::ParseStream| {
            let attrs = input.call(Attribute::parse_outer)?;
            let mut ty = <Type as syn::parse::Parse>::parse(input)?;
            if let Type::Path(tp) = &mut ty {
                tp.attrs = attrs;
            }
            Ok(ty)
        },
        "#[cfg(x)] u8",
    )
    .unwrap();
    if let Type::Path(tp) = &t1 {
        s14_attr_line(&mut out, "type", &tp.attrs);
    }
    let b1: Block = syn::parse_str("{ #[cfg(x)] let y = 1; }").unwrap();
    if let Stmt::Local(local) = &b1.stmts[0] {
        s14_attr_line(&mut out, "stmt-local", &local.attrs);
    }
    let b2: Block = syn::parse_str("{ #[cfg(x)] println!(); }").unwrap();
    if let Stmt::Macro(m) = &b2.stmts[0] {
        s14_attr_line(&mut out, "stmt-macro", &m.attrs);
    }
    let e2: Expr = syn::parse_str("match a { #[cfg(z)] 0 => 1, _ => 2 }").unwrap();
    if let Expr::Match(m) = &e2 {
        s14_attr_line(&mut out, "arm", &m.arms[0].attrs);
    }
    let e3: Expr = syn::parse_str("S { #[cfg(x)] x: 1, y: 2 }").unwrap();
    if let Expr::Struct(s) = &e3 {
        s14_attr_line(&mut out, "field-expr", &s.fields[0].attrs);
    }
    let p2: Pat = syn::parse::Parser::parse_str(Pat::parse_single, "S { #[cfg(x)] x, y }").unwrap();
    if let Pat::Struct(s) = &p2 {
        s14_attr_line(&mut out, "field-pat", &s.fields[0].attrs);
    }
    let f1 = syn::parse_file("fn f(#[cfg(x)] a: i32) {}").unwrap();
    if let Item::Fn(item_fn) = &f1.items[0] {
        if let FnArg::Typed(t) = &item_fn.sig.inputs[0] {
            s14_attr_line(&mut out, "fn-input", &t.attrs);
        }
    }
    let f2 = syn::parse_file("mod m { #![allow(dead_code)] fn g() {} }").unwrap();
    if let Item::Mod(m) = &f2.items[0] {
        let inner: Vec<Attribute> = m
            .attrs
            .iter()
            .filter(|a| matches!(a.style, AttrStyle::Inner(_)))
            .cloned()
            .collect();
        s14_attr_line(&mut out, "item-inner", &inner);
    }
    let e4: Expr = syn::parse_str("{ #![allow(x)] let y = 1; }").unwrap();
    if let Expr::Block(b) = &e4 {
        let inner: Vec<Attribute> = b
            .attrs
            .iter()
            .filter(|a| matches!(a.style, AttrStyle::Inner(_)))
            .cloned()
            .collect();
        s14_attr_line(&mut out, "block-inner", &inner);
    }
    let e5: Expr =
        syn::parse_str("#[cfg_attr(feature = \"serde\", derive(Debug))] { 1 }").unwrap();
    if let Expr::Block(b) = &e5 {
        s14_attr_line(&mut out, "meta-nested", &b.attrs);
    }
    // eq/hash/clone relations
    s14_eq_case(&mut out, "identical", "fn f() { 1 + 2 }", "fn f() { 1 + 2 }");
    s14_eq_case(&mut out, "whitespace", "fn f(){1+2}", "fn f() { 1 + 2 }");
    s14_eq_case(&mut out, "ident-diff", "fn f() { x }", "fn f() { y }");
    s14_eq_case(&mut out, "literal-repr", "const A: u32 = 1_000;", "const A: u32 = 1000;");
    s14_eq_case(&mut out, "attr-diff", "#[inline] fn f() {}", "fn f() {}");
    s14_eq_case(&mut out, "trailing-comma", "struct S { x: i32, }", "struct S { x: i32 }");
    s14_eq_case(&mut out, "paren-expr", "fn f() { (1) }", "fn f() { 1 }");
    s14_eq_case(&mut out, "type-diff", "fn f(x: u8) {}", "fn f(x: u16) {}");
    // float bits
    for repr in [
        "0.0",
        "-0.0",
        "1.0",
        "0.1",
        "3.141592653589793238462643383279502884197",
        "2.2250738585072014e-308",
        "5e-324",
        "2.4703282292062327e-324",
        "2.4703282292062328e-324",
        "1.7976931348623157e308",
        "1.7976931348623159e308",
        "1e309",
        "1e-400",
        "9007199254740993.0",
        "0.5",
        "1.00000000000000011102230246251565404236316680908203125",
        "123456789.123456789123456789",
        "3.4028235e38",
        "1.17549435e-38",
        "1.4e-45",
        "42",
        "1_000.000_001",
        "6.02e23",
        "0.30000000000000004",
    ] {
        s14_float_case(&mut out, repr);
    }
    s14_float_fuzz(&mut out, 200, -320, 629, "FFUZZ64");
    s14_float_fuzz(&mut out, 100, -45, 84, "FFUZZ32");
    for cp in [
        65u32, 95, 48, 181, 183, 903, 8204, 8205, 700, 1632, 1776, 8255, 8259, 65343,
        917760, 12441, 12539, 65381, 170, 186, 8544, 9312, 178, 188, 945, 20013, 128512,
        57344, 888, 1114111, 2304, 2364, 2437, 2509,
    ] {
        s14_xid_case(&mut out, cp);
    }
    out
}

fn s14_print_file(text: &str) -> String {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    match syn::parse_file(text) {
        Err(_) => "PRINTFILE err\n".to_string(),
        Ok(file) => format!("PRINTFILE {}\n", s14_normalize(&file.to_token_stream())),
    }
}

// Step 15: Unicode 16.0 XID boundary differential +
// strictness accept/reject cases. The boundary set is
// derived here by scanning unicode-ident 1.0.18
// (Unicode 16.0, pinned in Cargo.toml) transitions plus
// the proc-macro2 exception codepoints; the Pirbaba side
// embeds the same set from the UCD 16.0.0 tables, so a
// table error diverges the output.
fn s15_xid_case(out: &mut String, cp: u32) {
    let ch = char::from_u32(cp).unwrap();
    // ident/cont_ident measure Ident validity (the
    // proc_macro2 Ident::new property: XID_Start/Continue
    // plus the Rust continue exceptions), not parse
    // acceptance: syn::parse_str::<Ident>("a\u{1680}")
    // succeeds by skipping trailing lexer whitespace,
    // which conflates whitespace skipping with ident
    // validity (measured: U+1680 and U+200E).
    const CONT_EXCEPTIONS: [u32; 10] =
        [183, 903, 4969, 4970, 4971, 6618, 8204, 8205, 12539, 65381];
    let start = unicode_ident::is_xid_start(ch);
    let cont = unicode_ident::is_xid_continue(ch);
    let ident_ok = start;
    let cont_ok = cont || CONT_EXCEPTIONS.contains(&cp);
    // "_" is not XID_Start and not an Ident, but the
    // Pirbaba ident-valid check accepts it as a Rust
    // ident token shape (Step 14 convention).
    let ident = if cp == 95 { 1 } else { b01(ident_ok) };
    let _ = writeln!(
        out,
        "XID {:06x} start={} cont={} ident={} cont_ident={}",
        cp,
        b01(start),
        b01(cont),
        ident,
        b01(cont_ok)
    );
}

fn s15_kind_name(item: &Item) -> &'static str {
    match item {
        Item::Use(_) => "Use",
        Item::Fn(_) => "Fn",
        Item::Struct(_) => "Struct",
        Item::Enum(_) => "Enum",
        Item::Impl(_) => "Impl",
        Item::Trait(_) => "Trait",
        Item::Const(_) => "Const",
        Item::Static(_) => "Static",
        Item::Type(_) => "Type",
        Item::Mod(_) => "Mod",
        Item::Union(_) => "Union",
        Item::Macro(_) => "Macro",
        Item::ExternCrate(_) => "ExternCrate",
        Item::ForeignMod(_) => "ForeignMod",
        Item::TraitAlias(_) => "TraitAlias",
        Item::Verbatim(_) => "Verbatim",
        _ => "Verbatim",
    }
}

fn step15_cases() -> String {
    let mut out = String::new();
    out.push_str("STEP15\n");
    let mut set = std::collections::BTreeSet::new();
    for cp in 0..=0x10FFFFu32 {
        let ch = match char::from_u32(cp) {
            Some(c) => c,
            None => continue,
        };
        let prev = if cp == 0 {
            None
        } else {
            char::from_u32(cp - 1)
        };
        let next = char::from_u32(cp + 1);
        let s = unicode_ident::is_xid_start(ch);
        let c = unicode_ident::is_xid_continue(ch);
        let mut boundary = false;
        if let Some(p) = prev {
            if unicode_ident::is_xid_start(p) != s
                || unicode_ident::is_xid_continue(p) != c
            {
                boundary = true;
            }
        }
        if let Some(n) = next {
            if unicode_ident::is_xid_start(n) != s
                || unicode_ident::is_xid_continue(n) != c
            {
                boundary = true;
            }
        }
        if boundary {
            set.insert(cp);
        }
    }
    for cp in [183u32, 903, 4969, 4970, 4971, 6618, 8204, 8205, 12539, 65381] {
        set.insert(cp);
    }
    for cp in set {
        s15_xid_case(&mut out, cp);
    }
    let strict_cases: &[(&str, &str)] = &[
    ("raw-ident-struct", "struct r#type { r#match: i32 }"),
    ("macro-brace", "make_fn! { answer }"),
    ("macro-paren-semi", "make_fn!(answer, 42);"),
    ("macro-dollar-crate", "$crate::make_fn!();"),
    ("macro-leading-colon", "::make_fn!();"),
    ("extern-crate-self", "extern crate self as me;"),
    ("foreign-variadic", "extern \"C\" { fn printf(format: *const u8, ...) -> i32; }"),
    ("const-underscore", "const _: u8 = 1;"),
    ("trait-default-fn", "trait T { default fn f() {} }"),
    ("fn-gen-name", "fn gen() {}"),
    ("union-named", "union U { a: u32, b: f32 }"),
    ("enum-discriminant", "enum E { A = 1 << 4, B = -2 }"),
    ("field-default", "struct S { x: i32 = 3 }"),
    ("vis-crate", "pub(crate) fn f() {}"),
    ("vis-in-path", "pub(in crate::a) fn f() {}"),
    ("attr-forms", "#[derive(Debug)] #[doc = \"x\"] struct S;"),
    ("use-group", "use std::collections::{HashMap, BTreeMap as Map};"),
    ("trait-alias", "trait Iter = Iterator<Item = u8> + Clone;"),
    ("unsafe-extern-fn", "unsafe extern \"C\" fn f() {}"),
    ("const-async-fn", "const async fn f() {}"),
    ("macro-decl", "pub macro greet() {}"),
    ("keyword-struct-name", "struct fn {}"),
    ("keyword-field", "struct S { fn: i32 }"),
    ("keyword-variant", "enum E { fn }"),
    ("vis-junk", "pub(foo) fn f() {}"),
    ("attr-meta-junk", "#[foo bar] struct S;"),
    ("use-junk", "use std::;"),
    ("fn-inputs-junk", "fn f(a: i32 b: i32) {}"),
    ("fn-body-junk", "fn f() { let = 3; }"),
    ("fn-return-junk", "fn f() -> ;"),
    ("generics-junk", "struct S<fn> {}"),
    ("where-junk", "fn f() where fn: Clone {}"),
    ("impl-header-junk", "impl fn for S {}"),
    ("trait-bounds-junk", "trait T: fn {}"),
    ("type-target-junk", "type X = fn;"),
    ("const-type-junk", "const X: fn = 1;"),
    ("const-init-junk", "const X: i32 = ;"),
    ("static-underscore", "static _: i32 = 1;"),
    ("union-tuple", "union U(i32);"),
    ("union-unit", "union U;"),
    ("enum-paren-body", "enum E(A);"),
    ("struct-bracket-body", "struct S[i32];"),
    ("variant-vis", "enum E { pub A }"),
    ("variant-junk", "enum E { A i32 }"),
    ("field-double-comma", "struct S { x: i32,, y: i32 }"),
    ("macro-no-bang", "make_fn();"),
    ("macro-paren-no-semi", "make_fn!() fn f() {}"),
    ("pub-macro-invocation", "pub make_fn!();"),
    ("pub-impl", "pub impl S {}"),
    ("extern-crate-junk", "extern crate foo bar;"),
    ("foreign-abi-number", "extern 42 { fn f(); }"),
    ("mod-bracket", "mod m[fn f() {}]"),
    ("default-struct", "default struct S;"),
    ("async-struct", "async struct S;"),
    ("fn-arg-keyword", "fn f(fn: i32) {}"),
    ("lifetime-keyword", "struct S<'fn> { x: &'fn i32 }"),
    ("path-keyword-segment", "type X = std::fn;"),
    ("extern-abi-unsafe-order", "extern \"C\" unsafe fn f() {}"),
    ("verbatim-junk", "hello world;"),
    ("tuple-field-junk", "struct S(fn);"),
    ("named-field-no-colon", "struct S { x i32 }"),
    ("fn-bracket-inputs", "fn f[x: i32] {}"),
    ("fn-paren-body", "fn f() (1)"),
    ("macro-rules-no-body", "macro_rules! m;"),
    ];
    for (name, src) in strict_cases {
        match syn::parse_file(src) {
            Ok(file) => {
                let kinds: Vec<&str> =
                    file.items.iter().map(s15_kind_name).collect();
                let kinds = if kinds.is_empty() {
                    "-".to_string()
                } else {
                    kinds.join(",")
                };
                let _ = writeln!(
                    out,
                    "STRICT {} accept=1 items={} kinds={}",
                    name,
                    file.items.len(),
                    kinds
                );
            }
            Err(_) => {
                let _ = writeln!(
                    out,
                    "STRICT {} accept=0 items=0 kinds=-",
                    name
                );
            }
        }
    }
    out
}

fn step16_cases() -> String {
    let mut out = String::from("STEP16\n");
    let strict_cases: &[(&str, &str)] = &[
    ("stray-semi-item", "type A = u8;; type B = u8;"),
    ("stray-semi-use", "use std::fmt;;"),
    ("stray-semi-trait-member", "trait T { type A;; }"),
    ("stray-semi-impl-member", "struct S; impl S { const A: u8 = 1;; }"),
    ("stray-semi-foreign", "extern \"C\" { fn f();; }"),
    ("stray-semi-mod", "mod m;;"),
    ("macro-brace-semi", "make_fn! { answer };"),
    ("array-len-keyword", "type A = [u8; if];"),
    ("array-len-empty", "fn f(x: &[u8; ]) {}"),
    ("array-len-double-semi", "struct S { x: [u8;; 3] }"),
    ("array-len-junk", "type A = [u8; { 2 3 }];"),
    ("array-len-valid", "type A = [u8; { 2 + 3 }];"),
    ("repeat-len-junk", "fn f() { let a = [0; 3 3]; }"),
    ("const-arg-junk", "struct S<const N: usize = { 1 + 2 2 }>;"),
    ("const-arg-valid", "struct S<const N: usize = { 1 + 2 }>;"),
    ("method-keyword", "fn f(v: V) { v.continue(); }"),
    ("method-unsafe", "fn f(v: V) { v.unsafe(); }"),
    ("field-self", "fn f(v: V) { let _ = v.self; }"),
    ("field-super", "fn f(v: V) { let _ = v.super; }"),
    ("field-else", "fn f(v: V) { let _ = v.else; }"),
    ("method-raw", "fn f(v: V) { v.r#type(); }"),
    ("await-valid", "fn f(v: V) { let _ = v.await; }"),
    ("receiver-crate", "struct S; impl S { fn f(crate) {} }"),
    ("receiver-double-ref", "trait T { fn f(&&self); }"),
    ("fn-arg-bare-type", "fn f(i32) {}"),
    ("fn-arg-path-coloncolon", "fn f(r#let::i32) {}"),
    ("foreign-arg-no-colon", "extern \"C\" { fn printf(format, *const u8, ...) -> i32; }"),
    ("fn-arg-hack", "fn f(Vec<i32>) {}"),
    ("fn-ptr-arg-keyword", "type F = fn(i32, impl: &str) -> bool;"),
    ("fn-ptr-abi-number", "type G = unsafe extern 42u32 fn(*const u8) -> i32;"),
    ("fn-ptr-abi-valid", "type G = unsafe extern \"C\" fn(*const u8) -> i32;"),
    ("path-crate-args", "type N = std::collections::crate<String>;"),
    ("path-crate-turbofish", "fn f() { let _ = std::collections::crate::<String>::new(); }"),
    ("path-crate-first", "type N = crate::foo::Bar;"),
    ("path-super-super", "type N = super::super::Bar;"),
    ("qself-double-colon", "fn f() { let _ = <String>:::new(); }"),
    ("qself-valid", "fn f() { let _ = <String>::new(); }"),
    ("for-binder-junk", "type X = Option<for<dyn Fn(&u8) -> u8>>;"),
    ("tuple-type-missing-comma", "type X = (u8, u16 u32);"),
    ("tuple-type-valid", "type X = (u8, u16, u32);"),
    ("match-arm-missing-comma", "fn f() -> i32 { match 1 { 0 => 0 1 => 1, _ => 2 } }"),
    ("match-arm-block-no-comma", "fn f() -> i32 { match 1 { 0 => { 0 } 1 => 1, _ => 2 } }"),
    ("match-arm-try-comma", "fn f() -> i32 { match 1 { 0 => 1 ? _ => 2, } }"),
    ("slice-pat-range-half", "fn f(s: &[i32]) { let [first, second .., last] = s; }"),
    ("slice-pat-rest-junk", "fn f(s: &[i32]) { let [first, .. last] = s; }"),
    ("slice-pat-rest-valid", "fn f(s: &[i32]) { let [first, .., last] = s; }"),
    ("closure-move-junk", "fn f() { let c = const async move >> x: i32 | x; }"),
    ("closure-range-pat", "fn f() { let c = |value ... 9| value; }"),
    ("range-pat-closed-no-end", "fn f() { match 1 { 1..= => 1, _ => 2 } }"),
    ("let-or-pat", "fn f() { let _ | label; }"),
    ("let-mut-self", "fn f() { let mut self = 1; }"),
    ("vis-in-leading-colon", "pub(in ::shapes) struct S;"),
    ("assoc-type-where-empty", "trait T { type Pair: where; }"),
    ("assoc-type-bounds-empty-semi", "trait T { type Pair:; }"),
    ("break-else", "fn f() { let Some(x) = break else { return; }; }"),
    ("bound-fn-ptr-plus", "type X = impl Fn(u8) -> unsafe extern \"C\" fn(u8) -> u8 + Send + use<'a>;"),
    ("generic-param-empty-bounds", "struct S<T: = u8>;"),
    ("where-empty-bounds", "fn f<T>() where T: , {}"),
    ("assoc-constraint-empty-bounds", "type X = dyn Iterator<Item:>;"),
    ("static-no-type-verbatim", "pub(crate) static NAME = &str = \"syn\";"),
    ("static-no-init-verbatim", "static NAME: &str;"),
    ("const-no-init-verbatim", "const NAME: &str;"),
    ("closed-range-no-end", "fn f() { println!(\"hi\") ..= }"),
    ("closed-range-valid", "fn f() { let _ = 1..=9; }"),
    ("meta-gen-keyword", "#[cfg_attr(all(feature = \"x\", unix), derive(Debug), gen(transparent))] pub struct G(pub i32);"),
    ];
    for (name, src) in strict_cases {
        match syn::parse_file(src) {
            Ok(file) => {
                let kinds: Vec<&str> =
                    file.items.iter().map(s15_kind_name).collect();
                let kinds = if kinds.is_empty() {
                    "-".to_string()
                } else {
                    kinds.join(",")
                };
                let _ = writeln!(
                    out,
                    "STRICT {} accept=1 items={} kinds={}",
                    name,
                    file.items.len(),
                    kinds
                );
            }
            Err(_) => {
                let _ = writeln!(
                    out,
                    "STRICT {} accept=0 items=0 kinds=-",
                    name
                );
            }
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && args[1] == "--quote-cases" {
        print!("{}", quote_cases());
        return;
    }
    if args.len() == 2 && args[1] == "--hook-cases" {
        print!("{}", hook_cases());
        return;
    }
    if args.len() == 2 && args[1] == "--step14-cases" {
        print!("{}", step14_cases());
        return;
    }
    if args.len() == 2 && args[1] == "--step16-cases" {
        print!("{}", step16_cases());
        return;
    }
    if args.len() == 2 && args[1] == "--step15-cases" {
        print!("{}", step15_cases());
        return;
    }
    if args.len() == 3 && args[1] == "--print-file" {
        let raw = match std::fs::read(&args[2]) {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!("syn-oracle: cannot read {}: {}", args[2], err);
                exit(2);
            }
        };
        match String::from_utf8(raw) {
            Ok(text) => print!("{}", s14_print_file(&text)),
            Err(_) => print!("PRINTFILE err\n"),
        }
        return;
    }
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
    let mut file = match syn::parse_file(&text) {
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
        &format!(
            "FILE shebang={} frontmatter={} attrs={}",
            shebang_hex,
            if file.frontmatter.is_some() { "some" } else { "none" },
            file.attrs.len()
        ),
    );
    dump_attrs(&mut out, 1, &file.attrs);
    out.line(0, &format!("ITEMS {}", file.items.len()));
    for item in &file.items {
        dump_item(&mut out, 1, item);
    }
    dump_visit(&mut out, &file);
    dump_visit_mut(&mut out, &mut file);
    print!("{}", out.buf);
}
