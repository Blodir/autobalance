# Note for players
This autobalance setting has the following features:
- respects parties (unless disabled)
- doesn't respect avoids
- weighs down 0 chev (less than 5h played) and 1 chev (less than 15h played) players before matching. This means that new players are matched as if they were lower rated than their actual match rating (which is the population mean, 17os)

----------------------------------------------------

Optional with `high_os_bias: :logarithmic`:

And experimentally: weighs down players above the standard deviation of the match. This means that the highest OS players in the lobby get slightly better teams on average. Note that this has no effect on OS. If the game is balanced in your favor, you get less points for a win, and lose more points for a loss. The autobalance only impacts effective winrate. The rationale behind this heuristic is to discourage players from artificially keeping their rating low in order to get better teams.

This is achieved by applying log compression on ratings above mean + one standard deviation before balancing the game.

# (Beyond-All-Reason) Autobalance
Uses a native MIP-solver to optimize open-/trueskill game quality. Respects groups, but not avoids (as of now). Exposes elixir bindings that *should* make it a drop in addition to teiserver [algorithm_modules](https://github.com/beyond-all-reason/teiserver/blob/e7136b4f90701dbaf18097d407cb8475d38f99cf/lib/teiserver/battle/libs/balance_lib.ex#L49-L59).

# Repo
AI disclosure: the algorithm/MIP encoding is handwritten. AI was used for elixir bindings/build pipeline/testing.

Repo structure:
- `crates/autobalance` contains the actual solver call and encoding
- `crates/bench` simple benchmarks for testing from real-ish data (groups are omitted since we can't get that info from the replay server afaik)
- `bindings/elixir` contains the elixir bindings

The Hex build uses prebuilt GH release binaries that are built in GH actions.
