# Differential harness vs real syn

pirbaba-syn claims to clone syn's parser. This harness measures that
claim directly: both parsers dump the same canonical tree (dump spec
v1) for the same file, and the dumps must be **byte-identical**.

- Oracle side: `tools/oracle/` — a small Rust binary (`syn-oracle`)
  using real **syn 3.0.10** (pinned exactly, `Cargo.lock` committed,
  built `--locked` in CI).
- Pirbaba side: `tools/dump/` — `syn-dump`, written in Pirbaba
  against this package's own library.
- Runner: `scripts/diff_compare.sh` over a corpus (below).
- CI: the `differential` job in `.github/workflows/ci.yml`.

## Dump spec v1 (summary)

Indent is 2 spaces per depth. A dump is:

```
DUMP1
TOKENS
  <token lines>
FILE shebang=<hex|-> attrs=<n>
  <attr lines>
ITEMS <n>
  <item trees>
```

- Tokenize error: `DUMP1` + `TOKEN_ERROR` only.
- File parse error (tokens fine): TOKENS section, then `FILE_ERROR`.
- Token lines: `I <ident>` (raw idents keep `r#`), `L '<name>`,
  `P <char>` (one per char), `T <literal repr>`,
  `D <inner 0|1> <hex of trimmed doc body>`,
  `G <paren|bracket|brace|none>` … children … `/G`.
- Attr lines: `ATTR <canonical path> <Path|List|NameValue>` with
  children: `DOCVAL <hex>` for doc name-values, token lines for
  lists, an expr tree for other name-values.
- Trees: `ITEM`/`MEMBER` (kind, name, vis, flags; field and
  variant members have no flags field), `GENERICS`/
  `PARAM`/`WHERE`/`PRED`, `BOUND` + canonical bound token lines,
  `TYPE`, `PATH`/`SEG`/`ARG`, `EXPR`, `PAT`, `STMT`, `BLOCK`,
  `LIT <kind> suffix=<s|-> value=<...>`, `USE` + flattened
  `FLAT <path> rename=<name|->` lines. Child order follows syn
  struct field order; wrappers (`TYPE`, `INIT`, `TARGET`, `SELF`,
  `TRAIT`, `START`, `END`, `ELSE`, `GUARD`, `LEN`, `OUTPUT`,
  `REST`, `DISCR`, `GAT`, `PREDTEXT`, `FOR`, `DETAIL`) mark
  positions that would otherwise be ambiguous. The full
  order is documented in comments in both dumpers, which are the
  normative definition alongside this file.
- DERIVE subtree (Step 6), at item depth + 1 inside every
  struct/enum/union `ITEM` tree (any depth, incl. inline
  `mod` items), after the item's existing dump:
  `DERIVE data=<Struct|Enum|Union> name=<ident> vis=<vis>
  fields=<named|tuple|unit|-> semi=<0|1>` (`fields=-` for
  enum; `semi=1` only tuple/unit struct), then the
  DeriveInput attr lines, one `DERIVE_PATH <path>` per
  derive-list path (canonical segments, leading `::`
  kept, segment arguments dropped), then `IMPL_GENERICS` /
  `TY_GENERICS` / `TURBOFISH` / `WHERE_CLAUSE` headers
  (always emitted) each followed by token lines of that
  `split_for_impl` part (none when the part is empty),
  then `DFIELD name=<ident|-> vis=<vis>` per struct/union
  field or `DVARIANT name=<ident> fields=<kind>` per
  variant, each with attr lines, type tree and, when
  present, `DEFAULT` + expr tree (fields) or `DISCR` +
  expr tree (variants). The oracle builds a real
  `syn::DeriveInput` from the item; the Pirbaba side uses
  `SynItem::derive_input()` and re-tokenizes the canonical
  split text.
- VISIT section (Step 7), after the item trees: the
  visit event stream of the whole file, summarized as
  `VISIT` + one `VISITCOUNT <KindName> <n>` line per
  kind with a nonzero count (kind-name order) +
  `VISITHASH <hash>` over the emitted kind sequence in
  pre-order. Counts and hash are over the kinds each
  side emits: the oracle walks real syn's `Visit` trait
  and counts all 189 visit kinds; the Pirbaba side
  walks the `SynVisit` event stream (`syn_visit_file`)
  and emits 187 kinds (Frontmatter is not retained;
  TypeGroup/ExprGroup cannot arise from source text).
  The section therefore pins traversal order and node
  multiplicity, not node payloads (already pinned by
  the tree sections above). Exact 95/95 at Step 7 close
  means the per-kind counts and the kind-sequence hash
  matched on this corpus, where the non-emitted kinds
  do not occur; a corpus file exercising a non-emitted
  kind would diverge like any other mismatch, not be
  silently normalized.

## Normalizations (deliberate, both sides)

Each entry says what is erased and why. Anything not listed here is
compared exactly.

1. **Token shapes**: lifetimes merge `'`+ident into one `L` line;
   multi-char operators split into one `P` line per char; doc
   comments become `D` lines (oracle detects the
   `# [doc = "..."]` / `# ! [doc = "..."]` token pattern; Pirbaba
   has DOC tokens). Reason: the two tokenizers represent these
   differently; the normalized form is what both can emit exactly.
2. **Error messages and positions are omitted** (`TOKEN_ERROR` /
   `FILE_ERROR` only). Reason: message wording is not part of the
   parse-tree claim; whether a file parses at all still is.
3. **Attrs on expr/pat/type/predicate/arm/member nodes are
   omitted.** Reason: pirbaba-syn counts these but does not
   keep records for them, so there is nothing honest to
   compare yet. Item and file attrs *are* compared; since
   Step 6 field/variant attrs are compared in the DERIVE
   subtree (the MEMBER section still omits them) and
   generic-parameter attrs are compared through the
   IMPL_GENERICS token lines (the GENERICS PARAM section
   still omits them). Token-line encodings below (PREDTEXT,
   member INPUT) likewise strip attrs; where-predicate
   attrs are therefore also absent from WHERE_CLAUSE token
   lines on the Pirbaba side, so a corpus file with
   predicate attrs would diverge there honestly.
4. **Block inner attrs are omitted.** Reason: same
   counted-not-kept limit; syn hoists fn/mod inner attrs onto
   the item and its `Block` has no attrs field, so neither side
   has an honest per-block form to compare.
5. **Float literal value is base-10 digits, not bits.** Reason:
   pirbaba-syn's float parsing is documented as not correctly
   rounded for long digit strings; comparing digits compares the
   parse, not the rounding.
6. **Shebang is excluded from TOKENS** and reported as hex in the
   `FILE` line; a UTF-8 BOM is stripped. Reason: syn's `parse_file`
   treats the shebang line the same way.
7. **Macro bodies are token-normalized**, not parsed. Reason: syn
   does not parse macro token streams either.
8. **Bounds dump as canonical token lines** (`BOUND` + tokens)
   everywhere, instead of a structured bound tree. Reason:
   pirbaba-syn exposes canonical bound text at item/member level;
   one uniform form beats three partial ones. The tokens still pin
   maybe/paren/for-lifetimes/capture/path exactly.
9. **Literal raw-ness is erased** (raw string = `Str` with the same
   value hex; the TOKENS section still shows the raw repr).
   Reason: value equality is the semantic claim.
10. **Attr style (inner/outer) and meta-list delimiter are not
    dumped.** Position implies style in valid files; TOKENS still
    shows both.
11. **Member flags are always `-`** (impl/trait/foreign members;
    field/variant members have no flags field at all). Reason:
    pirbaba-syn member conversion drops const/async/unsafe/
    default/extern and static-mut. Item flags *are* compared
    (except `extern` on extern-crate/foreign-mod items, which
    the Pirbaba modifier loop never sets; `unsafe` still is).
12. **Member fn inputs are token lines** (`INPUT` + canonical
    input tokens, receiver and typed uniform), and a variadic
    fn (item or member) dumps no INPUT lines at all. Reason:
    conversion keeps only input text; and the fn-input parser
    has no `...` handling, so a variadic fn's structured
    inputs fall back to a count. Fn-pointer variadic is a flag
    only (argument name inaccessible); fn-pointer/closure
    `for<>` binders dump as `FOR` + binder tokens recovered
    from the printed form (no lifetimes accessor).
13. **Where predicates dump as `PREDTEXT` + whole-predicate
    tokens** (after the bounded type tree for type predicates).
    Reason: no predicate bound-text accessor, and the `for<>`
    binder only rides in the printed predicate.
14. **GAT generics dump as `GAT` + whole-argument tokens**,
    then the structured value type/expr or bounds. Reason: no
    accessor for the assoc item's own generic parameters.
15. **Expr/pat qself is `QSELF pos=-1`** (Expr::Path also dumps
    the qself type as tokens; struct/tuple-struct/path pats and
    struct exprs dump the flag line alone, after the
    `FLAGS rest=` line where present). Reason: only a
    HAS_QSELF flag is kept, no position/type accessor.
    Type::Path qself is dumped exactly (position + type tree).
16. **Method turbofish arguments are omitted** (only the
    `turbofish=` flag). Reason: no accessor for the arguments.
17. **Macro/verbatim members use the conversion shape**:
    `MEMBER Macro name=- vis=inherited flags=-` + `MACRO none`
    + whole-invocation tokens (path, `!`, delimited tokens);
    other sub-items as `MEMBER Item name=- vis=inherited
    flags=-` + `DETAIL` + tokens. Foreign static is a `Const`
    member with TYPE only; foreign type has no bounds/TARGET.
    Reason: that is what member conversion preserves.
18. **Doc values are trimmed** (spaces/tabs) in `DOCVAL` for
    both `///` and `#[doc = "..."]` forms. Reason: after
    parsing, syn cannot tell the two forms apart (both are a
    `doc` name-value with a leading-space value), so the
    Pirbaba side trims its attr-form value to match.
19. **Parenthesized path-argument input names are omitted**
    (`INPUT` + type tree). Reason: no name accessor there.
    Fn-pointer input names *are* dumped (`INPUT <name|->`).
20. **VISIT compares kind counts + a kind-sequence hash,
    not full event payloads.** Reason: event name/text/
    span payloads duplicate what the tree sections
    already pin; counts + hash pin exactly what Step 7
    adds — pre-order traversal shape and node
    multiplicity over the emitted kinds. The oracle
    counts all 189 upstream `Visit` kinds; pirbaba-syn
    emits 187 kinds (Frontmatter is not retained;
    TypeGroup/ExprGroup cannot arise from source text).
    Exact 95/95 at Step 7 close therefore means counts
    plus sequence hash matched on this corpus, where
    the non-emitted kinds do not occur. Any kind one
    side emits and the other does not — including a
    future corpus file exercising a non-emitted kind —
    shows up as a count/hash divergence, not a silent
    normalization.

## Corpus

- `tools/corpus/snippets/*.rs` — hand-written files (24 at
  Step 5, derive snippets 25-27 at Step 6, visit/fold 28 at
  Step 7, meta 29 at Step 8, frontmatter/macro-declarative
  30-31 at Step 9, doc/raw-attr 32, async closures 33,
  const-generics/GAT/precise-capturing/let-chains 34,
  and corpus/fuzz regression shapes 35-36 at Step 10),
  covering the
  constructs pirbaba-syn claims: all item
  kinds, generics/where/bounds (incl. GATs, precise capture,
  parenthesized and `?Sized` bounds), all type variants, expression
  precedence/closures/match/struct literals/let-chains, patterns,
  every literal form (raw/byte/C-string/escapes/suffixes), nested
  use trees with rename/glob/self, doc comments and attrs,
  `macro_rules!` plus macro calls, impl/trait/associated items,
  foreign mods, unions, raw identifiers, a shebang script.
  Snippet 30 is a deliberate reject-parity file
  (frontmatter fence, which syn 3.0.10 does not parse);
  the rest are valid Rust syntax. `gen { yield ... }`
  is likewise rejected by syn 3.0.10 (no ExprGen) and by
  pirbaba-syn at expression level (in-binary case), but
  is not a corpus file: the fn-body raw-text fallback
  would mask file-level reject parity.
- Real corpus (CI only, fetched at run time, never committed):
  top-level `src/*.rs` of the published **syn 3.0.10**,
  **quote 1.0.47**, and **proc-macro2 1.0.107** crates from
  static.crates.io (Step 5 scope, kept so the old baseline
  stays comparable), plus — Step 10 widening — recursive
  `src/**/*.rs` excluding `src/tests/**` of exact-pinned
  **serde_derive 1.0.219** (derive-heavy), **heck 0.5.0**,
  **itoa 1.0.15**, **ryu 1.0.20**, **unicode-ident 1.0.18**,
  and **memchr 2.7.4** (arch/unsafe/intrinsic-heavy). This
  is the hard test: real code, not snippets written to pass.
  The workflow prints the fetched file count per crate.

## Measured results (Step 5 close)

CI run 51036679086, commit 74844ab, both jobs green:

- Corpus: 91 files, 37,952 lines, 1,229,229 bytes
  (24 snippet files + top-level `src/*.rs` of syn 3.0.10 /
  quote 1.0.47 / proc-macro2 1.0.107, fetched in CI).
- **Exact 91, allowlisted 0, divergent 0.** The allowlist
  is empty.
- Progression: first full compare exact 24 / divergent 67
  (run 51033137049) -> fix batch 1 exact 67 / divergent 24
  (51034606427) -> fix batch 2 exact 91 / divergent 0.
- Regression: `run_tests.sh` 11/11, in-binary cases
  PASS 757/757.

Scope, honestly: exact-match on this corpus only, under
the normalizations above. Fields covered by a lossy
encoding (predicate text, GAT generics, expr/pat qself
position, method turbofish arguments, member
flags/attrs/inputs, macro `name() {}` form) are compared
only in that encoded form, not proven equal in full;
visit/fold (Step 7 event-stream + fold subset since),
structured meta parsing and `LitStr::parse`
remain missing (see [PARITY.md](PARITY.md)).

## Measured results (Step 6 close, Pirbaba 0.12.0)

CI run 51040911016, commit 5175a6a, both jobs green,
Pirbaba 0.12.0 pinned (`PIRBABA_VERSION=0.12.0`):

- Corpus: 94 files, 38,153 lines, 1,232,687 bytes
  (27 snippet files + top-level `src/*.rs` of syn 3.0.10 /
  quote 1.0.47 / proc-macro2 1.0.107, fetched in CI).
- **Exact 94, allowlisted 0, divergent 0.** The allowlist
  is empty. Every struct/enum/union item in the corpus
  now also compares its DERIVE subtree.
- Progression: first Step 6 compare exact 91 /
  divergent 3 (run 51040543343, commit a176d31; that run
  installed Pirbaba 0.13.0, published mid-step, because
  CI then took the latest release) -> fix batch exact 94
  / divergent 0 on pinned 0.12.0 (51040911016). The three
  divergences were the three new snippets: where-clause
  trailing comma missing from WHERE_CLAUSE tokens
  (25/26) and a snippet using precise capturing in a
  where bound, which upstream syn rejects there (27).
- Regression: `run_tests.sh` 12/12, in-binary cases
  PASS 846/846 (757 + 89 derive cases).

## Pirbaba 0.13.0 re-pin slice

After the Step 6 close above, CI was re-pinned from
Pirbaba 0.12.0 to released 0.13.0 (floor 0.13) in a
separate labelled slice, with a third `sy1-probe` job
(not a required gate) that builds a synthetic ~530-line
branch-heavy consumer function over `SynExpr`
(`tools/sy1-probe/`) and reports `SY1_PROBE_RESULT`
(builds-and-runs / segfault exit 139 / diagnostic) for
the SY1 large-function shape on 0.13.0. Verdict (CI run
51041835777, commit eb3a3e6, all three jobs green,
Pirbaba 0.13.0): `run_tests.sh` 12/12 (cases PASS
846/846), differential corpus 94 files / 38,153 lines /
1,232,687 bytes, **exact 94, allowlisted 0, divergent
0** — counts unchanged from the 0.12.0 close. SY1 probe:
`SY1_PROBE_RESULT=builds-and-runs pirbaba=0.13.0 exit=0`
(the synthetic large function builds and prints
`sy1-probe ok`; this is the shape class, not the exact
original 279-line `dump_expr`, so it does not by itself
prove SY1 fixed upstream).

## Measured results (Step 7 close)

CI run 51056675219, commit f21327b, all three jobs
green, Pirbaba 0.13.0:

- Corpus: 95 files, 38,440 lines, 1,239,955 bytes
  (28 snippet files + top-level `src/*.rs` of syn 3.0.10 /
  quote 1.0.47 / proc-macro2 1.0.107, fetched in CI).
- **Exact 95, allowlisted 0, divergent 0.** The allowlist
  is empty. The new `VISIT`/`VISITCOUNT`/`VISITHASH`
  section is part of every dump from this step on, so
  the visit event stream is included in the exact match:
  the oracle counts all 189 visit kinds, pirbaba-syn
  emits 187 kinds (Frontmatter is not retained;
  TypeGroup/ExprGroup cannot arise from source text),
  and exact 95/95 means per-kind counts plus the
  kind-sequence hash matched on this corpus, where the
  non-emitted kinds do not occur.
- Progression: compile red 51050479602 (`sy_parse_attrs`
  arity) -> compile red 51051680904 (`SynVisit` method
  order; SY2 candidate, see
  [PIRBABA_PROBLEMS.md](PIRBABA_PROBLEMS.md)) ->
  differential exact 63 / divergent 32 (51052033694) ->
  94 / 1 (51055123940) -> 95 / 0 (51056675219).
- Regression: `run_tests.sh` 14/14, in-binary cases
  PASS 932/932 (846 + 86 visit/fold cases). Library
  `src/lib.prr` 13,736 lines. SY1 probe
  builds-and-runs, exit 0.

## Differential fuzz (Step 10)

`tools/oracle/src/bin/fuzzgen.rs` (`syn-fuzzgen`, CI-only
Rust, no extra dependencies) plus `scripts/fuzz_compare.sh`
run after the corpus compare in the `differential` job.
Both modes are seeded and deterministic (xorshift64*;
per-file streams derived from the master seed, so a
seed/count pair reproduces byte-identical inputs and
extending the count does not rewrite earlier cases):

- **Grammar fuzz** — seed `2026122201`, 2500 files.
  Valid-ish Rust composed from nested templates: types
  (generic paths, references, slices/arrays with const
  lengths, tuples, pointers, fn pointers, `impl`/`dyn`
  bounds with precise capturing, qself), expressions
  (binary/cast/call/method/index/field, closures and
  async closures, async/unsafe/const blocks, match with
  guards, if/while let-chains, struct literals, macros,
  try/await, raw address), patterns (or/range/struct/
  tuple/slice/reference/@), statements, items
  (struct/enum/trait/impl/type/const/static/use/mod/
  union), generics/where/GAT shapes, and meta attributes
  (derive/cfg_attr/repr/custom nested/name-value, raw
  strings, `#[doc = "..."]`). Gate: the oracle must
  accept every generated file (a both-reject case is a
  generator artifact and fails), and both dumps must be
  byte-identical.
- **Mutation fuzz** — seed `2026122202`, 2500 files.
  The committed snippets are tokenized by a small source
  scanner in the generator (idents/raw idents, lifetimes
  vs char literals, quoted/raw/byte/C strings, numbers,
  multi-char punct, comments/doc comments, shebang) and
  exactly one seeded mutation is applied per output:
  delete, duplicate, swap adjacent, or replace a
  punct/ident/lifetime/literal token. `manifest.tsv`
  records source snippet, operator, token index, and
  old/new text. Gate: dumps must be byte-identical when
  both sides accept, and neither dumper may crash or
  exceed the 2-second per-file timeout. Accept/reject
  mismatch is counted by direction and reported, not
  gated: pirbaba-syn's file parser is deliberately
  permissive (raw-text fallback for bodies/types it
  cannot structure yet, PARITY.md), so mutated-invalid
  files often still parse here with a fallback node
  where syn rejects — a documented deviation whose
  counted rate is the regression signal, not an
  allowlist entry. When both reject, error shape is
  not compared (normalization 2).

The runner prints one summary line per mode with exact /
divergent / agree-accept / agree-reject / mismatch /
crash counts, and copies the first 20 divergent cases
per mode (input, both dumps, diff) under
`/tmp/fuzz-out/failures/` for the CI artifact. There is
no fuzz allowlist: a divergence is a pirbaba-syn bug to
fix, a documented deviation to record here and in
PARITY.md with a counted classification, or a generator
artifact to fix in the generator — never silently
dropped. Counts are scoped to these seeds/templates/
snippets; they are not a universal parity claim.

Doc-token normalization note (Step 10): a literal
`#[doc = "..."]` / `#![doc = "..."]` sequence now dumps
as the same `D` line on both sides — the oracle detects
the proc-macro2 token pattern, and the Pirbaba dump
normalizes its `#` + bracket-group tokens the same way.
The library lexer itself still tokenizes the attribute
form as `#` + group (documented deviation in
PARITY.md); only the dump spec treats the forms alike,
exactly as it already did for `///` / `//!`.

## Measured results (Step 10 close, Pirbaba 0.13.1)

CI run 51111121231, commit 222ab66, all three jobs green:

- Corpus: **187 files, 66,905 lines, 2,290,829 bytes**
  (36 snippets + 151 real files: syn 3.0.10 48,
  quote 1.0.47 7, proc-macro2 1.0.107 12,
  serde_derive 1.0.219 18, heck 0.5.0 9, itoa 1.0.15 2,
  ryu 1.0.20 16, unicode-ident 1.0.18 2,
  memchr 2.7.4 37). Before Step 10: 98 files /
  38,532 lines / 1,241,416 bytes.
- **Exact 187, allowlisted 0, divergent 0.**
- Grammar fuzz seed 2026122201, 2500 files:
  **exact 2500, divergent 0, oracle_reject 0,
  pirbaba_reject 0, both_reject 0, crash 0.**
  Progression: exact 1939 / oracle_reject 479 ->
  2224 / 267 -> 2376 / 116 -> 2482 / 18 -> 2500 / 0
  (generator validity fixes; both-accept divergences
  were pirbaba-syn bugs, fixed with snippet 35-36
  regressions).
- Mutation fuzz seed 2026122202, 2500 files:
  **agree-accept exact 454, agree-accept divergent 0,
  agree-reject 810, mismatch 1236
  (mismatch_permissive 1235, mismatch_strict 1),
  crash 0.** Progression: agree-accept divergent
  30 -> 8 -> 5 -> 0 (meta/derive/pat strictness,
  trailing-plus bounds, doc lit, field shorthand,
  gen struct literal, for-range, use-self flatten).
  The mismatch rate is the documented permissive
  raw-fallback deviation above; the single strict
  mismatch (oracle accepts, pirbaba-syn rejects) is
  counted in the same line and not separately gated.
- Regression: in-binary cases **1074/1074**,
  `run_tests.sh` **16/16**, SY1 probe builds-and-runs.

Scope, honestly: exact-match on this corpus and these
fuzz seeds/templates/snippets only, under the
normalizations above. Accept/reject parity is NOT
claimed (mutation mismatch 1236/2500); file-level
reject parity for `gen { yield .. }` is masked by the
fn-body fallback and not claimed.

## How to run

CI runs everything. Locally (with both binaries built):

```sh
ORACLE=tools/oracle/target/release/syn-oracle \
PIRBABA_DUMP=tools/dump/syn-dump \
  sh scripts/diff_compare.sh tools/corpus/snippets

ORACLE=tools/oracle/target/release/syn-oracle \
PIRBABA_DUMP=tools/dump/syn-dump \
FUZZGEN=tools/oracle/target/release/syn-fuzzgen \
  sh scripts/fuzz_compare.sh tools/corpus/snippets /tmp/fuzz-out
```

The runner prints one status line per file (`exact` /
`allowlisted` / `DIVERGENT` plus the first 40 diff lines), a summary
with corpus file/line/byte counts, and writes per-file dumps to
`${DIFF_OUT:-/tmp/diff-out}` (`<n>.oracle`, `<n>.pirbaba`,
`<n>.path`). Exit status is nonzero iff any non-allowlisted file
diverges. A dumper crashing on a corpus file counts as a divergence
for that file, with its exit code and stderr folded into its dump.

## Allowlist policy

`tools/allowlist.txt` lines are `<path-substring> <reason...>`. A
diverging file whose path contains an entry's substring is reported
as `allowlisted` and does not fail the run — but it is **counted**
in the summary, never silent.

Rules:

- Only **pre-documented, understood** deviations may be listed: the
  reason must say what differs and why it is accepted (link the
  parity doc entry). "Parser bug, will fix" is not a reason; that
  stays divergent and red.
- One entry per deviation, as narrow a substring as possible.
- Entries are removed when the deviation is fixed; a stale entry
  that no longer matches any divergence should be deleted in the
  same change that fixes it.
- The list starts empty. The first entry needs the same scrutiny as
  a parity-doc downgrade, because that is what it is.

## Pirbaba 0.13.1 re-pin slice

After Step 7 (proven on pinned Pirbaba 0.13.0, run
51057387456), CI was re-pinned to released Pirbaba
**0.13.1** (floor 0.13.1, package 0.7.1) in a labelled
slice. 0.13.1 ships the SY1 else-if-depth fix
(pirbaba-lang main `24eac849`); the sy1-probe job now
builds the original unsplit dump_expr shape (one
function, 40-branch else-if chain) instead of the
earlier sequential-if synthetic probe. Differential
corpus and counts are unchanged by the re-pin; the
verdict is recorded in the CHANGELOG 0.7.1 entry.

## Step 8 META subtree

Every ATTR now carries a META subtree after its spec
children: `META <Path|List|NameValue> delim=<paren|
bracket|brace|none> style=<outer|inner>`, then for
lists the nested items recursively (`META_ITEM <path>
<kind> delim=<...>`, name-value items with a
`META_VALUE <ExprKind>` child), parsed as
Punctuated<Meta, Comma> on both sides
(`META_ITEMS_ERROR` on failure). Corpus snippet 29
(meta shapes: qualified/leading-colon attr paths,
bracket/brace delimiters, cfg_attr nesting, repr
align, empty list, trailing comma, unsafe) joins the
corpus: 96 files. Measured (CI run 51083668424,
Pirbaba 0.13.1): exact 96 / allowlisted 0 /
divergent 0. Normalization note: `#[doc = "..."]`
literal form is not in the corpus — proc-macro2
tokenizes it as a doc token, the Pirbaba lexer emits
`#` + bracket group (token-layer deviation); the meta
layer handles it and it is unit-tested.

Step 9 additions: the `FILE` line gains
`frontmatter=<none|some>` (oracle reads
`file.frontmatter`; syn 3.0.10 always reports `none`),
and a VISITMUT section (`VISITMUT total=` +
`VISITMUTCOUNT <KindName> <n>` + `VISITMUTHASH`) follows
VISIT: the oracle walks real `syn::visit_mut::VisitMut`
(same kind ids; `visit_attributes_mut`, the one extra
method, recurses unrecorded), the Pirbaba side emits its
event stream. Corpus snippets 30 (frontmatter fence:
token lines + `FILE_ERROR` on both sides) and 31 (macro
declarative verbatim + macro_rules) join: 98 files.
Measured (CI run 51088546646, Pirbaba 0.13.1): exact
98 / allowlisted 0 / divergent 0, corpus 98 files /
38,532 lines / 1,241,416 bytes.

## Step 11 quote/custom-token cases

`syn-oracle --quote-cases` and `syn-dump --quote-cases`
print the same 30 case lines (`scripts/quote_compare.sh`
diffs them byte for byte, no allowlist; CI differential
job runs it after the fuzz step). 22 QUOTE cases drive
real syn `parse_quote!` (stmt/expr/item/derive/type/pat/
path/generics/bound/meta/lit/attribute/block/use-tree/
file, repetition `,*` `;*` `*`, Option interpolation,
scalar repeated
in repetition) against `SynQuote` + `syn_parse_quote_as`;
the compared text is the token-normalized print
(proc-macro2 Display shape: tokens space-separated,
brace groups padded). Parse-failure cases compare only
the `err` verdict: upstream parse_quote! panics (the
oracle catches the panic), pirbaba-syn returns a
positioned SynError — documented deviation, messages
are not compared. 8 CUSTOM cases drive real
`custom_keyword!` / `custom_punctuation!` against
`SynCustomKeyword` / `SynCustomPunctuation` over
`SynParseInput`: keyword parse + remaining, prefix
rejection with exact upstream message, bool-key value,
`<=>` joint parse, spaced `< = >` rejection with exact
message, `%%` partial consumption of `%%=`, `</>` path
separator, `::` parse. Remaining-token text is
token-normalized on both sides.

## Step 12 hook cases

`syn-oracle --hook-cases` and `syn-dump --hook-cases`
print the same 16 case lines (`scripts/hook_compare.sh`
diffs them byte for byte, no allowlist; CI differential
job runs it after the quote step). Cases drive real syn
`Visit`/`VisitMut`/`Fold` impls overriding selected
per-node methods (visit_expr_binary, visit_item_fn,
visit_expr skip + visit_ident, visit_attribute,
visit_meta_list, visit_lifetime, nested binary
recurse/skip, visit_ident_mut rename,
visit_attributes_mut clear, binary replace,
visit_lifetime_mut rename, fold_lit_int, fold_expr_call,
fold_ident, fold_attributes) against the `SynHooks`
registry equivalents. Counts compare exact; result text
is space-stripped on both sides (token spacing
normalization). The binary-replace oracle overrides
`visit_expr_mut` (upstream `visit_expr_binary_mut`
cannot change the node variant); the registry replaces
at the ExprBinary kind — same output text.

## Step 14 blocker-fix cases

`syn-oracle --step14-cases` and `syn-dump --step14-cases`
print the same case lines (`scripts/step14_compare.sh`
diffs them byte for byte, no allowlist; CI differential
job runs it after the hook step, plus `--print-file`
over the snippet + real-crate corpus):

- PRINT/ROUNDTRIP (30 cases): canonical item/file print
  vs oracle `quote::ToTokens`, token-leaf normalized —
  spacing and punct jointness erased, punct split to
  single chars, lifetime as one leaf, trailing comma
  before a closing delimiter dropped, doc attributes
  collapsed to `DOC<inner>:<body>`. Roundtrip reparses
  the printed text and requires the same normalized
  print. `--print-file` applies the same comparison to
  every corpus file (shebang stripped on the Pirbaba
  side; upstream `File` tokens exclude it).
- ATTR (12 cases): expr/pat/type/stmt-local/stmt-macro/
  arm/field-expr/field-pat/fn-input/item-inner/
  block-inner/meta-nested attr count, meta kind, path
  and normalized meta text. The main dump still omits
  node attrs on both sides (documented normalization);
  these cases are the extended ATTR/META evidence.
- EQ (8 cases): eq / hash-equality / clone-eq relations
  vs upstream extra-traits (oracle built with
  `extra-traits`). Hash values and Debug text differ
  by design; only the relations compare.
- FLOAT64/FLOAT32 (24 reprs) + FFUZZ64 (200) / FFUZZ32
  (100) deterministic LCG digit strings: bit patterns
  vs Rust `parse::<f64/f32>` (underscores stripped,
  matching base10_digits).
- XID (34 codepoints): XID_Start/XID_Continue and
  ident accept/reject vs syn `Ident` parsing. Tables
  are Unicode 15.0; upstream unicode-ident 1.0.18 is
  Unicode 16.0, so generated cases avoid 16.0-only
  codepoints and the delta is the documented remainder.

Measured (CI run 51145769244, Pirbaba 0.13.1): step14
cases exact **463/463**, print-file corpus exact
**187/187**, divergent 0, allowlisted 0.

## Step 15 differential (Unicode 16 XID + strictness)

- `--step15-cases` (scripts/step15_compare.sh, no
  allowlist): 3254 XID boundary codepoints (every
  Unicode 16.0 XID_Start/XID_Continue range start/end
  +/-1, deduplicated, surrogates excluded, plus Rust
  continue exceptions) with start/cont vs
  unicode-ident 1.0.18 and ident/cont_ident validity
  (Ident::new property; parse acceptance conflates
  trailing lexer whitespace — measured U+1680/U+200E),
  plus 64 strictness accept/reject cases with item
  kinds. Oracle unicode-ident is pinned `=1.0.18`
  (Unicode 16.0); the lockfile had drifted to 1.0.27
  (Unicode 18.0) before this step.
- Fuzz now also runs fresh seeds (grammar 2026122301,
  mutation 2026122302) and prints mismatch classes
  (count direction op kinds) from the accepting
  side's item kinds; mismatch stays counted, not
  gated; agree-accept divergence and crashes gate.
- Measured (CI run 51222543461, Pirbaba 0.13.1):
  step15 exact 3319/3319; grammar 2500/2500 both
  seeds; mutation seed 2026122202 agree-accept 455,
  divergent 0, agree-reject 2023, mismatch 22
  (permissive 22, strict 0; was 1236 = 1235/1);
  fresh seed 2026122302 agree-accept 404, divergent
  0, agree-reject 2061, mismatch 35 (permissive 32,
  strict 3); crash 0 both. Remainder classes are
  small: largest original-seed classes are duplicate
  mutations of the Type snippet (3) and ForeignMod
  snippet (3); fresh-seed largest is duplicate Type
  snippet (5). No single construct dominates; the
  remainder is expr/type-level permissiveness plus
  3 fresh-seed strict cases.

## Step 16 differential (strictness remainder)

- Harness: fuzz mismatch lines now carry the full
  manifest row (`MISMATCH <direction> file=.. op=..
  src=.. tok=.. old=[..] new=[..]`) so each remainder
  construct is identifiable from the CI log alone. Two
  fresh seed rounds added to CI (grammar 2026122401 /
  mutation 2026122402 and grammar 2026122501 /
  mutation 2026122502, 2500 files each), for four
  grammar + four mutation seeds total. Mismatch stays
  counted, not gated; agree-accept divergence and
  crashes gate.
- `--step16-cases` (scripts/step16_compare.sh, no
  allowlist): 65 strictness accept/reject cases with
  item kinds (stray semis, array/const junk, keyword
  members, receiver/fn-input junk, fn-pointer ABI/name,
  path/qself, for-binder, tuple/match commas, slice-pat
  ranges, closure junk/range pat, let or-pat/mut-self,
  vis leading colon, assoc/empty bounds, break-else,
  bound fn-ptr plus, static/const verbatim forms,
  closed-range end, meta `gen`), exact 66/66 with
  header.
- Probe (CI run 51229767735): fresh grammar seed
  2026122401 divergent 2 (precise-capture bounds after
  bare-fn return merged into the return type; fixed by
  without-plus bare-fn output), fresh mutation seed
  2026122402 mismatch 27 (permissive 26, strict 1).
  First full fresh-seed-3 measurement (run
  51232025202): mutation 2026122502 mismatch 3
  (permissive 1, strict 2) + 1 agree-accept divergent
  (`gen` meta segment).
- Measured (CI run 51235171022, all 4 jobs green,
  Pirbaba 0.13.1): corpus 187 files / 66,941 lines /
  2,291,588 bytes exact 187/187 allowlisted 0;
  print-file 187/187; grammar seeds 2026122201,
  2026122301, 2026122401, 2026122501 exact 2500/2500
  each (oracle/pirbaba reject 0, crash 0); mutation
  mismatch **0** on all four seeds — 2026122202
  agree-accept 456 / agree-reject 2044 (was 22),
  2026122302 403 / 2097 (was 35), 2026122402 419 /
  2081 (probe 27), 2026122502 436 / 2064 (first full
  3); agree-accept divergent 0, crash 0 everywhere.
  Quote 30/30, hooks 16/16, step14 463/463, step15
  3319/3319, step16 66/66, in-binary cases 1283/1283.
  Remainder by class: none measured on these seeds.
  Accept/reject parity is claimed seed-scoped only.

## Step 17 differential (harder fuzz evidence)

- Harness: the default `legacy` fuzz profile is unchanged
  for the Step 10-16 seeds. The opt-in `hard17` profile
  rotates twelve grammar families by file index
  (`deep_expr`, `gat_precise`, `let_chain_async_yield`,
  `const_generics`, `attrs_meta`, `raw_lifetimes`,
  `types_paths`, `patterns`, `items_modules`,
  `derive_shapes`, `macros_tokens`,
  `literals_visibility`) and ten mutation operators
  (`delete`, `duplicate`, `swap`, `replace`,
  `multi_delete`, `multi_duplicate`, `multi_swap`,
  `delimiter_break`, `keyword_inject`, `token_move`).
  The runner prints family/operator counts from the
  manifests. Six fresh hard17 rounds run in CI
  (grammar seeds 2026122601, 2026122701, 2026122801,
  2026122901, 2026123001, 2026123101; mutation seeds
  2026122602, 2026122702, 2026122802, 2026122902,
  2026123002, 2026123102; 2500 files each), taking the
  measured total to ten grammar + ten mutation seeds.
  Hard17 mutation rounds gate mismatch at zero via
  `MUTATION_MAX_MISMATCH=0`; legacy rounds keep their
  historical counted-not-gated rule. No allowlist.
- Measured (CI run 51270231641, all 4 jobs green,
  Pirbaba 0.13.1): grammar exact **2500/2500 on all ten
  seeds** (legacy 2026122201, 2026122301, 2026122401,
  2026122501; hard17 2026122601, 2026122701, 2026122801,
  2026122901, 2026123001, 2026123101; 25,000 files,
  divergent/reject/crash 0). Mutation mismatch **0/2500
  on all ten seeds** (25,000 files; agree-accept exact
  3,497, agree-reject 21,503, divergent 0, crash 0):
  legacy agree-accept/reject 456/2044, 403/2097,
  419/2081, 436/2064; hard17 289/2211, 321/2179,
  286/2214, 287/2213, 311/2189, 289/2211. Corpus
  187/187 + print 187/187, step16 66/66, step15
  3319/3319, step14 463/463, quote 30/30, hooks 16/16,
  in-binary cases 1328/1328, consumer-proof pass.
  Accept/reject parity is claimed seed-scoped only.
- Findings fixed by class (each with regression cases,
  45 new in-binary cases): late where clause after an
  assoc-type/alias target; const/default-const
  impl/trait/auto-trait as Item::Verbatim and structured
  auto/unsafe-auto trait; duplicate/out-of-order item
  modifiers (incl. duplicated extern ABI aliasing the
  mut flag bit) with async/const extern fn accepted;
  bare struct-literal `..` rest (`has_rest` keys off the
  rest expression); empty `<> where` generics dump;
  non-path trait impl and definition-less type as
  Verbatim (verbatim items carry only token detail);
  trailing `+` bounds before a brace body; let-else
  trailing-brace init rejection; async/~const bound
  rejection; impl/trait member-kind restriction;
  variadic comma requirement; keyword macro-invocation
  name rejection; Fn-sugar paren args on a lone keyword
  segment and non-index field-member literals rejected;
  `#[doc = 1]` visit literal kind; while-let match call
  trailer binding; named-variadic visit shape; empty
  lifetime-parameter bounds. No allowlist growth, no
  generator artifacts: every divergence was a genuine
  pirbaba-syn bug or dump normalization gap.
