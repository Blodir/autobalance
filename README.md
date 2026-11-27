# Autobalance

Autobalance is a Rust library with an Elixir binding. The core crate lives in
`crates/autobalance`. The Rustler crate in `bindings/elixir/native/autobalance_nif`
adapts it to Elixir. Future language bindings can live in their own directories
under `bindings/` and depend on the same core crate.

## Develop the Rust library

Install Rust 1.93 or later and run this from the repository root.

```sh
cargo test --workspace --locked
```

Run `cargo run -p bench --locked` to compare Autobalance against observed BAR
replay teams. The evaluator reads `crates/bench/data/matches.json` and fetches
the first page of qualifying replays when the cache is missing. It submits each
player as a solo group and reports the gap between the highest and lowest team
rating totals for both assignments.

The comparison skips a match if any recorded player rating is zero or below.
The cache also records an estimated OpenSkill mean for positive ratings by
adding the replay's uncertainty.
[BAR rating guide](https://www.beyondallreason.info/guide/rating-and-lobby-balance#match-rating)

## Elixir

See [Elixir development and Hex releases](bindings/elixir/README.md) for the
Mix project in `bindings/elixir/`.
