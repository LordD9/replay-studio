# Replay Studio

Read [ARCHITECTURE.md](ARCHITECTURE.md) first.

`cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass. The workspace lints, `clippy.toml` files and `crates/conventions` enforce the mechanical rules. This file holds only what they cannot check.

## Rules

- A deterministic rule becomes a type, a lint or a test, never a sentence. If you write "always" or "never" in a doc or comment, encode it instead and delete the sentence.
- Comments explain what the code cannot: a fact about the game data, a unit, an invariant. Never a restatement of the code, never an excuse. Deferred work goes in a GitHub issue.
- Make illegal states unrepresentable. A field that only exists for one kind of event belongs in that variant, not in an `Option` on every event.
- Game crates (`[package.metadata.replay-studio] kind = "game"`) are pure: bytes in, typed model out. I/O lives in the binary.
- Test through the public API with literal expected values. A synthetic fixture says so in its header and links the issue for real data.
- Never commit a real `Player.log` with other players' ids unless their ids are replaced.
- Never weaken a lint or a convention test to make a change pass. Changing a rule is its own commit.

## Legacy

`legacy/` is read-only reference. Port behaviour from it, do not edit it.
