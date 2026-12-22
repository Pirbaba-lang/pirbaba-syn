# Parity — pirbaba-syn vs syn 3.0.10 (upstream @7774c5a)

Step 1 is **lexer/TokenStream (the proc-macro2 layer syn
stands on) + a first AST item subset**. Package 0.1.0,
requires Pirbaba >= 0.12 (compiler 0.13 unreleased at ship
time; built only on released Pirbaba). This is not full syn
parity. DONE = implemented and covered by a passing test in
`scripts/run_tests.sh` / `tests/cases`. PARTIAL = subset,
different API spelling, or implemented without a dedicated
test. MISSING = not implemented.

Scale check (measured at Step 1): upstream syn is ~51,809
LOC in `src/` (~28,722 hand-written + ~23,087 generated
trait impls), plus proc-macro2's lexer underneath. This
library covers the slice below in one file, `src/lib.prr`
(~2,100 lines).

| Area | Upstream API | Status | Step 1 scope / gap |
|---|---|---|---|
| Token stream | proc-macro2 `TokenStream`, `TokenTree` | PARTIAL | Handle + indexed access (`len`, `token_kind/text/extra`, spans, `group_stream`); no iterator protocol, no `FromStr` spelling (`syn_tokenize(src, err)`) |
| Ident | `Ident`, raw idents, keyword rejection | PARTIAL | Lexed incl. `r#raw` (extra flag); XID validation NOT done (any non-ASCII byte accepted); keyword rejection at AST name positions not done |
| Lifetime | syn `Lifetime { apostrophe, ident }` | PARTIAL | First-class LIFETIME token (deviation: upstream is Punct+Ident); raw lifetimes `r#'a` missing |
| Literal | proc-macro2 `Literal`, syn `Lit` (9) | PARTIAL | All lexed forms + suffixes (str/byte-str/c-str/raw/char/byte/int/float); bool is an ident token upstream too; value unescaping (`LitStr::value`, `LitInt::base10_digits`) MISSING |
| Punct | `Punct` + `Spacing::Joint/Alone` | PARTIAL | Deviation: one token per multi-char operator (`::`, `->`, `..=`, `<<=`, ...) instead of one Punct per char; extra = joint-adjacency flag |
| Group | `Group`, `Delimiter` | DONE | Nested `()` `[]` `{}`, child stream, inner-source text; `Delimiter::None` missing |
| Span | proc-macro2 `Span` | PARTIAL | Per-token start/end line/col/byte (col counts codepoints); no `Span::call_site`, join, or hygiene |
| Comments | discarded; doc → `#[doc = "..."]` | PARTIAL | Plain comments discarded (nested block comments); doc comments are DOC tokens (deviation) and become `doc` attributes in the AST layer |
| Errors | syn `Error` (span + message, combine) | PARTIAL | `SynError` kind/message/line/col/byte; no combine, no `to_compile_error` |
| Printing | `quote::ToTokens`, `TokenStream: Display` | PARTIAL | Token-level printing, spacing normalized like upstream; re-lex roundtrip tested; AST printing MISSING |
| Parse entry | `parse_file`, `parse_str`, `Parser`, `Parse` trait | PARTIAL | `syn_parse_file` (BOM + shebang + inner attrs + items) and `syn_tokenize`; no user `Parse` impls, no peek/lookahead API |
| File | `File { shebang, frontmatter, attrs, items }` | PARTIAL | Shebang/attrs/items done; syn-3 frontmatter MISSING |
| Attributes | `Attribute`, `Meta` (Path/List/NameValue) | DONE | Outer/inner, doc comments, meta classification, path + raw tokens |
| Visibility | `Visibility` (Public/Restricted/Inherited) | DONE | `pub`, `pub(crate)` etc. with restricted-path text |
| Item: Use | `ItemUse`, `UseTree` (5) | PARTIAL | Tree captured as text + ident count; structured UseTree MISSING |
| Item: Fn | `ItemFn`, `Signature` | PARTIAL | Name, generics/where raw, inputs text + count, return text, const/async/unsafe/extern flags, body presence; body is token text, not `Block`; receiver/arg structure MISSING |
| Item: Struct | `ItemStruct`, `Fields` (3) | DONE | Named/tuple/unit, fields with name/type/vis, generics/where |
| Item: Enum | `ItemEnum`, `Variant` | DONE | Variants with tuple/named payload text and discriminant text |
| Item: Impl | `ItemImpl` | PARTIAL | Generics, trait vs self-type split at `for`, negative impl flag, members (fn/const/type names); where-clause folds into self-type text |
| Item: Trait | `ItemTrait` | PARTIAL | Bounds text, where text, members; supertrait structure MISSING |
| Item: Const/Static | `ItemConst`, `ItemStatic` | DONE | Name (incl. `const _`), type text, expr text, `static mut` flag |
| Item: Type | `ItemType` | DONE | Name, generics/where, aliased type text |
| Item: Mod | `ItemMod` | DONE | Declaration and inline (inner items as members) |
| Item: Union | `ItemUnion` | DONE | Named fields like struct |
| Item: Macro | `ItemMacro`, `macro_rules` | PARTIAL | Name + body token text + delimiter; rules structure MISSING |
| Item: ExternCrate / ForeignMod | `ItemExternCrate`, `ItemForeignMod` | DONE | Rename text; abi text + foreign members |
| Item: TraitAlias | `ItemTraitAlias` | PARTIAL | Bounds text |
| Item: Verbatim | `Item::Verbatim` | DONE | Fallback capture to `;` / brace group |
| Generics | `Generics`, params, bounds, where | PARTIAL | Raw inner text only; structured params/bounds/`for<>`/PreciseCapture MISSING |
| Type | `Type` (15 variants) | MISSING | Types are raw text everywhere in Step 1 |
| Path | `Path`, generic arguments | MISSING | Paths are raw text |
| Expr | `Expr` (40 variants) | MISSING | Bodies/initializers/discriminants are token text |
| Pat | `Pat` (18 variants) | MISSING | — |
| Stmt/Block | `Stmt`, `Block`, `Local` | MISSING | — |
| DeriveInput | `DeriveInput`, `Data` | MISSING | Struct/enum item data is the Step-1 stand-in |
| Punctuated | `Punctuated<T,P>` | MISSING | Comma splitting is internal only |
| visit / visit-mut / fold | generated traversal traits | MISSING | — |
| clone/extra-traits | `Clone`, `Debug`/`Eq`/`Hash` impls | MISSING | Handles are copyable addresses; no deep clone/eq |
| parse_quote / custom_keyword / custom_punctuation | macros | MISSING | — |
| meta structured parsing | `Meta` helpers, `parse_args` | MISSING | Raw attribute tokens only |
| Feature flags | derive/full/parsing/printing/visit/... | MISSING | One configuration: items + tokens |
| syn-3 surface | frontmatter, `Safety`, `gen fn`, contracts | MISSING | `gen fn` falls to verbatim |

## Step 2 candidates (user gate)

1. Structured `Type` + `Path` + `Generics` parsing (the
   layer derive-style consumers need first).
2. `Expr`/`Stmt`/`Pat` subset (fn bodies as AST).
3. Literal value layer (`LitStr::value` unescaping,
   `LitInt` digits/suffix) + structured `UseTree`.
4. Differential harness vs real syn+proc-macro2 token
   streams on a corpus (needs a Rust tool in CI; the repo
   itself stays Pirbaba/shell only).
