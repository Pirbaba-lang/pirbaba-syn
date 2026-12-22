# Parity — pirbaba-syn vs syn 3.0.10 (upstream @7774c5a)

Step 2 is **lexer/TokenStream (the proc-macro2 layer syn
stands on) + AST item subset + structured Type / Path /
Generics**. Package 0.2.0,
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
(~4,700 lines after Step 2).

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
| Printing | `quote::ToTokens`, `TokenStream: Display` | PARTIAL | Token-level printing + canonical Type/Path/Generics/bound printing (Step 2), spacing normalized; item-level printing MISSING |
| Parse entry | `parse_file`, `parse_str`, `Parser`, `Parse` trait | PARTIAL | `syn_parse_file`, `syn_tokenize`, `syn_parse_type/path/generics/bound` (Step 2); no user `Parse` impls, no peek/lookahead API |
| File | `File { shebang, frontmatter, attrs, items }` | PARTIAL | Shebang/attrs/items done; syn-3 frontmatter MISSING |
| Attributes | `Attribute`, `Meta` (Path/List/NameValue) | DONE | Outer/inner, doc comments, meta classification, path + raw tokens |
| Visibility | `Visibility` (Public/Restricted/Inherited) | DONE | `pub`, `pub(crate)` etc. with restricted-path text |
| Item: Use | `ItemUse`, `UseTree` (5) | PARTIAL | Tree captured as text + ident count; structured UseTree MISSING |
| Item: Fn | `ItemFn`, `Signature` | PARTIAL | Name, structured generics/where, structured inputs (receiver + typed args) + count, structured return type, const/async/unsafe/extern flags, body presence; body is token text, not `Block`; arg patterns beyond `mut name`/`_` are not structured |
| Item: Struct | `ItemStruct`, `Fields` (3) | DONE | Named/tuple/unit, fields with name/type/vis + structured field type nodes, structured generics/where |
| Item: Enum | `ItemEnum`, `Variant` | DONE | Variants with structured tuple payload (tuple node) / named fields (sub-members), discriminant text |
| Item: Impl | `ItemImpl` | PARTIAL | Structured generics/where, structured trait + self types, negative impl flag, members with structured nodes; raw-capture fallback keeps Step 1 text behaviour |
| Item: Trait | `ItemTrait` | PARTIAL | Structured supertrait bounds + where, members with structured nodes (assoc-type bounds/defaults, fn receiver/return) |
| Item: Const/Static | `ItemConst`, `ItemStatic` | DONE | Name (incl. `const _`), structured type node + type text, expr text, `static mut` flag |
| Item: Type | `ItemType` | DONE | Name, structured generics/where, assoc-type bounds, structured aliased type node |
| Item: Mod | `ItemMod` | DONE | Declaration and inline (inner items as members) |
| Item: Union | `ItemUnion` | DONE | Named fields like struct, structured field types |
| Item: Macro | `ItemMacro`, `macro_rules` | PARTIAL | Name + body token text + delimiter; rules structure MISSING |
| Item: ExternCrate / ForeignMod | `ItemExternCrate`, `ItemForeignMod` | DONE | Rename text; abi text + foreign members |
| Item: TraitAlias | `ItemTraitAlias` | PARTIAL | Structured bounds + bounds text |
| Item: Verbatim | `Item::Verbatim` | DONE | Fallback capture to `;` / brace group |
| Generics | `Generics`, params, bounds, where | PARTIAL | Structured lifetime/type/const params (bounds, defaults), `for<>` binders, where type+lifetime predicates, precise capturing `use<...>`; param/predicate attrs counted, not kept; no eq predicate upstream in 3.0.10 |
| Type | `Type` (15 variants) | PARTIAL | 14 variants structured + printed (array/fn-ptr/impl-trait/infer/macro/never/paren/path/ptr/reference/slice/trait-object/tuple/verbatim); `Group` (invisible delimiter) cannot arise from source text; type attrs counted, not kept; `dyn * Trait` not verbatim-captured |
| Path | `Path`, generic arguments | PARTIAL | Leading `::`, segments, `self`/`Self`/`super`/`crate`/`$crate`, qualified `<T as Trait>::Assoc` (qself + position), angle + turbofish + parenthesized Fn-sugar arguments, all 6 `GenericArgument` forms; parenthesized args attach in bound position only, like upstream |
| Expr | `Expr` (40 variants) | MISSING | Bodies/initializers/discriminants are token text |
| Pat | `Pat` (18 variants) | MISSING | — |
| Stmt/Block | `Stmt`, `Block`, `Local` | MISSING | — |
| DeriveInput | `DeriveInput`, `Data` | MISSING | Struct/enum item data is the Step-1 stand-in |
| Punctuated | `Punctuated<T,P>` | PARTIAL | Indexed access over params/args/bounds/elems/predicates; no iterator protocol, trailing punct not exposed |
| visit / visit-mut / fold | generated traversal traits | MISSING | — |
| clone/extra-traits | `Clone`, `Debug`/`Eq`/`Hash` impls | MISSING | Handles are copyable addresses; no deep clone/eq |
| parse_quote / custom_keyword / custom_punctuation | macros | MISSING | — |
| meta structured parsing | `Meta` helpers, `parse_args` | MISSING | Raw attribute tokens only |
| Feature flags | derive/full/parsing/printing/visit/... | MISSING | One configuration: items + tokens + type/path/generics |
| syn-3 surface | frontmatter, `Safety`, `gen fn`, contracts | MISSING | `gen fn` falls to verbatim |

## Step 2 deviations (documented, deliberate)

- Bound modifiers: upstream syn 3.0.10's
  `TraitBoundModifiers` is an empty struct; `[const]` /
  `const` bounds parse to `TypeParamBound::Verbatim`
  upstream, and there is no `~const` or `async` modifier
  field. Step 2 mirrors that: all four forms become
  verbatim bounds (printed token-spaced). `?Sized` (`maybe`)
  and precise capturing `use<...>` are structured.
- Const arguments/defaults accept a negative literal
  (`const N: i32 = -1`) in addition to upstream's
  literal/ident/block forms.
- Bare trait objects (`Trait + Send`, `for<'a> Fn(...)`,
  `'a + Trait`) parse as `TraitObject` without `dyn`,
  matching upstream `Type` parsing.
- Generics/where/bounds text fields on items are now the
  canonical printed form of the structured nodes (Step 1
  kept raw token-spaced text); structured parse failure
  falls back to the Step 1 raw capture, so no item is lost.
- Attrs on types/params/predicates/args are counted on the
  node (`attr_count`), the attr records are not kept.

## Step 3 candidates (user gate)

1. `Expr`/`Stmt`/`Pat` subset (fn bodies as AST).
2. Literal value layer (`LitStr::value` unescaping,
   `LitInt` digits/suffix) + structured `UseTree`.
3. Differential harness vs real syn+proc-macro2 token
   streams on a corpus (needs a Rust tool in CI; the repo
   itself stays Pirbaba/shell only).
4. `DeriveInput` (derive-consumer entry point on top of
   the Step 2 generics/type layer).
5. Freeze at 0.2.0 / registry publish + signing.
