# Changelog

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
