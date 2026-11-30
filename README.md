# (Beyond-All-Reason) Autobalance

Uses a native MIP-solver to optimize open-/trueskill game quality. Respects groups, but not avoids (as of now). Exposes elixir bindings that *should* make it a drop in addition to teiserver [algorithm_modules](https://github.com/beyond-all-reason/teiserver/blob/e7136b4f90701dbaf18097d407cb8475d38f99cf/lib/teiserver/battle/libs/balance_lib.ex#L49-L59).

AI disclosure: the algorithm/MIP encoding is handwritten. AI was used for elixir bindings/hex builds/testing.

Repo structure:
- `crates/autobalance` contains the actual solver call and encoding
- `crates/bench` simple benchmarks for testing from real-ish data (groups are omitted since we can't get that info from the replay server afaik)
- `bindings/elixir` contains the elixir bindings

The Hex build uses prebuilt GH release binaries that are built in GH actions.
