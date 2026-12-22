# API — pirbaba-syn Step 1 (0.1.0)

All entry points take a `&bodlano SynError` out-param:
`err.is_ok()` / `err.kind() == 0` on success; on failure
`err.kind()`, `err.message(out)`, `err.line()`, `err.col()`,
`err.byte()` locate the problem. Owned text is appended to
a caller-owned `nijlekha` out-param (clear it first with
`nijlekha_khali` when reusing). Handles are shared word
buffers; nothing is freed (epoch = process, pirbaba-clap
pattern).

## Entry points

| English | Banglish | Bangla | Upstream |
|---|---|---|---|
| `syn_tokenize(src, err) -> TokenStream` | `syn_token_koro` | `সিন_টোকেন_করো` | `parse_str::<TokenStream>` |
| `syn_parse_file(src, err) -> SynFile` | `syn_file_parse_koro` | `সিন_ফাইল_পার্স_করো` | `syn::parse_file` |
| `syn_error_notun() -> SynError` | `syn_bhul_notun` | — | — |
| `syn_item_kind_name(kind, out) -> bul` | — | — | `Item` variant name |

## TokenStream

- `len()` / `doirgho()`, `is_empty()` / `khali_ki()`
- `token_kind(i)` — `SYN_TOK_IDENT/LIFETIME/LITERAL/PUNCT/GROUP/DOC`
- `token_text(i, out)` — source text (group: inner source;
  doc: comment body)
- `token_extra(i)` — group: delimiter (`SYN_DELIM_*`);
  literal: `SYN_LIT_*`; ident: 1 if raw; doc: 1 if inner;
  punct: 1 if joint-adjacent
- `token_start_byte/end_byte/line/col/end_line/end_col(i)`
  — span (1-based line/col, col counts codepoints)
- `group_stream(i)` / `dol_stream(i)` — child TokenStream
- `to_string(out)` / `lekha_koro(out)` — printed form,
  spacing normalized; re-lexing yields the same tokens

## SynFile

- `item_count()` / `item_sonkha()`, `item(i) -> SynItem`
- `shebang(out) -> bul`
- `attr_count()`, `attr_path(i, out)`, `attr_tokens(i, out)`,
  `attr_meta(i)` — inner attributes (`SYN_META_*`)

## SynItem

- `kind()` / `dhoron()` — `SYN_ITEM_*`
- `name(out)` / `nam(out)` (empty for use/impl/foreign)
- `vis()` — `SYN_VIS_*`; `vis_text(out)` — restricted path
- `detail(out)` / `extra(out)` — per kind: use tree / fn
  inputs + return / struct-enum body text / impl self type
  + trait / trait bounds / const-static type + expr / type
  target / macro body / foreign abi
- `generics(out)`, `where_clause(out)` — raw inner text
- `flags()` — `SYN_FLAG_*` bits (const/async/unsafe/extern/
  mut/negative-impl/unit/tuple/named/inline-mod/default)
- `count1()` — inputs / fields / variants / members /
  use idents / macro delimiter; `count2()` — fn has body
- `line()`, `col()`, `start_byte()`, `end_byte()`
- `attr_count()`, `attr_path/tokens/meta(i)` — outer attrs
  (doc comments appear as path `doc`, meta name-value)
- `member_count()` / `sodossho_sonkha()`,
  `member_kind(i)` (`SYN_MEMBER_*`), `member_name(i, out)`,
  `member_type(i, out)`, `member_vis(i)`,
  `member_extra(i, out)` — fields, variants (extra =
  discriminant), impl/trait/foreign/mod members

## Constants

Token/literal/item/visibility/meta/member/error/flag
constants are `SYN_*` in English, with Banglish
(`token_porichoy`, ...) and Bangla (`টোকেন_পরিচয়`, ...)
aliases for the token kinds. Type names stay English —
Pirbaba has no type alias (pirbaba-clap CL1).
