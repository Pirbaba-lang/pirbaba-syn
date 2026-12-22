# API — pirbaba-syn Step 2 (0.2.0)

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
| `syn_parse_type(src, err) -> SynType` | `syn_type_parse_koro` | `সিন_টাইপ_পার্স_করো` | `parse_str::<Type>` |
| `syn_parse_path(src, err) -> SynPath` | `syn_path_parse_koro` | `সিন_পথ_পার্স_করো` | `parse_str::<Path>` |
| `syn_parse_generics(src, err) -> SynGenerics` | `syn_generics_parse_koro` | `সিন_জেনেরিক্স_পার্স_করো` | `parse_str::<Generics>` (+ optional where) |
| `syn_parse_bound(src, err) -> SynBound` | `syn_bound_parse_koro` | — | `parse_str::<TypeParamBound>` |
| `syn_error_notun() -> SynError` | `syn_bhul_notun` | — | — |
| `syn_item_kind_name(kind, out) -> bul` | — | — | `Item` variant name |
| `syn_type_kind_name(kind, out) -> bul` | — | — | `Type` variant name |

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
  target (+ assoc bounds in `extra`) / macro body / foreign abi
- `generics(out)`, `where_clause(out)` — canonical printed
  params / predicates (Step 1 raw text on fallback)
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
- Step 2 structured: `generics_node()`, `where_node()`
  (-> `SynGenerics`), `type_node()` (fn return / const
  type / alias target / impl self), `trait_type_node()`,
  `bound_count/kind/text/path(i)` (supertraits / trait
  alias / assoc bounds), `input_count/kind/name/type/text(i)`
  (fn args incl. receiver), `member_type_node(i)`,
  `member_generics/where(i)`, `member_bound_count/text(i, j)`,
  `member_input_count/text(i, j)` (member fn args),
  `variant_field_count(i)`, `variant_field_name/type(i, j, out)`,
  `variant_field_type_node(i, j)`

## SynType

- `kind()` / `dhoron()` — `SYN_TYPE_*`; `flags()` —
  `SYN_NFLAG_*`; `attr_count()`; `is_empty()`
- `to_string(out)` / `lekha_koro(out)` — canonical printed
  form; re-parsing it yields the same structure
- `elem()` — array/slice/paren/group/reference/ptr element
- `path()` — path/macro types; `lifetime(out)` — reference
  lifetime; `text(out)` — array length / verbatim / abi;
  `macro_tokens(out)` — macro delimiter + tokens
- `bound_count()`, `bound_kind(i)` (`SYN_BOUND_*`),
  `bound_text(i, out)`, `bound_path(i)` — impl trait /
  trait object bounds
- `elem_count()`, `elem_at(i)`, `input_name(i, out)`,
  `output()` — tuple elements / fn-pointer inputs + output
- `qself_type()`, `qself_position()` — qualified paths

## SynPath

- `to_string(out)`, `leading_colon()`, `segment_count()`,
  `segment_name(i, out)`, `segment_args_kind(i)`
  (`SYN_ARGS_NONE/ANGLE/PAREN`), `segment_turbofish(i)`
- `arg_count(i)`, `arg_kind(i, j)` (`SYN_GARG_*`),
  `arg_name(i, j, out)`, `arg_text(i, j, out)`,
  `arg_type(i, j)` (type/assoc value/Fn input),
  `arg_bound_count/text(i, j, k, out)` (constraints),
  `output(i)` (Fn-sugar return)
- `get_ident(out) -> bul`, `is_ident(name) -> bul`

## SynGenerics

- `to_string(out)` — `<params>` plus where clause when
  present; `where_to_string(out)`, `where_node()`
- `param_count()`, `param_kind(i)` (`SYN_PARAM_*`),
  `param_name/text(i, out)`, `param_bound_count(i)`,
  `param_bound_text(i, j, out)`, `param_default_type(i)`,
  `param_type(i)` (const param), `param_default_text(i, out)`
- `where_count()`, `predicate_kind(i)` (`SYN_PRED_*`),
  `predicate_text(i, out)`, `predicate_type(i)`,
  `predicate_bound_count(i)`

## SynBound

- `kind()` (`SYN_BOUND_*`), `flags()`, `to_string(out)`,
  `path()`, `lifetime(out)`, `captured_count()`,
  `captured_name(i, out)` (precise capturing),
  `lifetimes_text(out)` (`for<...>` binder)

## Constants

Token/literal/item/visibility/meta/member/error/flag and
Step 2 type/args/generic-arg/param/bound/predicate/arg/node-
flag constants are `SYN_*` in English, with Banglish
(`token_porichoy`, ...) and Bangla (`টোকেন_পরিচয়`, ...)
aliases for the token kinds. Type names stay English —
Pirbaba has no type alias (pirbaba-clap CL1).
