# Changelog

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
