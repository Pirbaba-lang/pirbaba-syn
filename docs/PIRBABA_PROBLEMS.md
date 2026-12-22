# Pirbaba problems faced building pirbaba-syn

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat (queued; must not derail its current
priority); this repo never patches the compiler. All on
released Pirbaba **0.12.0** unless stated (0.13.0-dev is
unreleased and not depended on).

Inherited context from pirbaba-clap (already reported
there, not re-filed): CL1 no type alias (type names stay
English), CL36 ~512 impl-method cap (lean std imports),
CL45 `boraddo` contents unspecified (explicit zeroing).

## Step 1

No new compiler/stdlib problems hit while writing Step 1.
(CI green on commit c58a5da, run 50977552057, Pirbaba 0.12.0,
in-binary cases PASS 144/144; anything later steps surface
will be logged here as SY1... with a minimal repro before
the fix round.)
