# Changelog

## 0.5.0 — Step 5 (2026-12-22)

- Differential harness vs real syn 3.0.10: `tools/oracle/`
  (`syn-oracle`, Rust, syn pinned exactly + `Cargo.lock`,
  built `--locked` in CI only) and `tools/dump/`
  (`syn-dump`, Pirbaba) both emit canonical dump spec v1;
  `scripts/diff_compare.sh` requires byte-identical dumps
  over `tools/corpus/snippets/` (24 hand-written files) and,
  in CI, the real top-level `src/*.rs` of the published
  syn 3.0.10 / quote 1.0.47 / proc-macro2 1.0.107 crates
  (fetched at run time, never committed). Spec,
  normalizations and allowlist policy: `docs/DIFF.md`;
  CI `differential` job. Where this library has no accessor
  yet (predicate bound text, GAT generics, member
  flags/attrs/structured inputs, expr/pat qself position,
  method turbofish args, ...), the spec encodes the lossy
  form both sides can emit and the gap is listed in
  `docs/PARITY.md` — nothing is silently faked.
  DIFF-RESULTS-PENDING
- `SynItem::inner_count()` / `inner_item(i)`: inline body
  sub-items (mod inner items; impl/trait/foreign share the
  parse) as full `SynItem` trees, instead of only the lossy
  member conversion. Found by the harness (mod trees could
  not be dumped recursively); +3 in-binary cases
  (693 -> 696).

## 0.4.0 — Step 4 (2026-12-22)

- Literal value layer (`SynLit`, syn `src/lit.rs`):
  `value_string` / `value_bytes` / `value_char` /
  `value_byte` / `value_bool` with full unescaping
  (simple escapes, `\xNN` ASCII range rule for str/char,
  `\u{...}` 1-6 digits with underscore and scalar rules,
  line continuation, raw strings with hash counts),
  byte-string non-ASCII rejection, C-string NUL rules
  (`\0`/`\x00`/`\u{0}`/raw NUL all rejected), `suffix`,
  `base10_digits` at arbitrary precision (radix prefixes,
  underscores, float exponent normalization),
  `parse_i64` / `parse_u64` / `parse_f64` with overflow
  errors, and `syn_lit_*_new` constructors with
  re-quoting. Invalid literals return
  `SYN_ERR_INVALID_LITERAL` positioned into the repr
  (upstream unwraps/panics; documented deviation).
  Reachable via `syn_parse_lit`, `SynExpr::lit()`,
  `SynPat::lit()`, `TokenStream::token_lit()`.
- Structured `UseTree` (all 5 syn variants: Path / Name /
  Rename incl. `as _` / Glob / Group with nesting,
  trailing comma, empty group), leading `::`,
  `self`/`crate`/`super` roots, canonical printing, and
  a flatten helper (full paths + renames). Integrated
  into use items (`use_tree()`, `use_leading_colon()`,
  canonical `detail` text, group idents now counted in
  `count1`); raw capture fallback retained. Standalone
  `syn_parse_use_tree` with Banglish + Bangla aliases.

## 0.3.0 — Step 3 (2026-12-22)

- Structured Expr / Stmt / Pat layer: 38 of syn's 40 `Expr`
  variants structured (Group/Verbatim cannot arise from
  source text in this lexer, like Type::Group), 17 of 18
  `Pat` variants (Verbatim partial), all 4 `Stmt` variants
  plus `Block`, match `Arm`, struct `FieldValue`/`FieldPat`.
  Precedence-climbing parser following syn's precedence
  table (assign/range/or/and/compare/bit/shift/sum/product/
  cast), comparison-chaining error, range-not-LHS rule,
  struct literals forbidden in scrutinee position,
  let-chain RHS at Compare precedence, closure vs `|`
  disambiguation, tuple-index float-literal splitting
  (`t.0.1`). Canonical printing for all of it.
- Integrated into items: fn bodies (incl. member fns) are
  structured `Block` (`body_block()` / `member_body_block()`),
  const/static initializers, enum discriminants and assoc
  const defaults are `Expr` nodes (`expr_node()` /
  `member_expr_node()`), array lengths are `Expr` nodes
  (`SynType::len_expr()`), const generic arguments keep
  their `Expr`, fn argument patterns are `Pat` nodes
  (`input_pat()`). Raw-text fallback retained so no earlier
  item is lost.
- Standalone `syn_parse_expr` / `syn_parse_pat` /
  `syn_parse_stmt` / `syn_parse_block` with Banglish +
  Bangla aliases, `syn_expr_kind_name` / `syn_pat_kind_name`.
  Cast types no longer swallow a following binary `+`
  (`x as i32 + 1`).

## 0.2.0 — Step 2 (2026-12-22)

- Structured Type / Path / Generics layer: every syn `Type`
  variant source syntax can produce, `Path` with angle /
  turbofish / parenthesized Fn-sugar arguments and all
  `GenericArgument` forms, qualified paths with qself,
  generic params (lifetime/type/const, bounds, defaults),
  bounds (`?Sized`, `for<>`, precise capturing `use<...>`,
  verbatim `[const]`/`const`/`~const`/`async` mirroring
  upstream syn 3.0.10), where type/lifetime predicates.
  Canonical printing for all of it.
- Integrated into items: fn inputs/receiver/return,
  struct/enum/union field types, variant payloads, impl
  trait/self/where, trait supertraits + assoc-type
  bounds/defaults, type-alias targets, const/static types.
  Raw-text fallback retained so no Step 1 item is lost;
  generics/where/bounds text fields are now canonical.
- Standalone `syn_parse_type` / `syn_parse_path` /
  `syn_parse_generics` / `syn_parse_bound` with Banglish +
  Bangla aliases. Field/member comma splitting is now
  angle-depth aware (`HashMap<K, V>` fields).

## 0.1.0 — Step 1 (2026-12-22)

- Rust lexer in Pirbaba (the proc-macro2 layer syn stands
  on): idents incl. raw, lifetimes, literals with suffixes
  (str/byte-str/c-str/raw/char/byte/int/float), multi-char
  punct operators, nested groups, comments/doc comments,
  per-token spans, positioned errors, TokenStream printing.
- First AST layer: `syn_parse_file` (BOM, shebang, inner
  attributes) and the item subset use / fn / struct / enum /
  impl / trait / const / static / type / mod / union /
  macro / extern crate / foreign mod / trait alias /
  verbatim, with attributes, visibility, generics/where raw
  text, fields/variants/members.
- Trilingual entry points (English/Banglish/Bangla).
- Upstream reference: dtolnay/syn 3.0.10 @7774c5a.
  Requires Pirbaba >= 0.12. MIT OR Apache-2.0.
