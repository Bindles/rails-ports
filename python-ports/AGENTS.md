# Agent rules for this workspace

This is a Cargo workspace of small Rust crates. Each crate ports a Python
package (PyPI) or standard-library module. Work is split into cards; a card
owns a fixed set of paths.

## Read first

1. `TASKS.md` — the board, the cards and the backlog.
2. `docs/CONTRACTS.md` — the public API contract of every crate on the board.

## Hard rules

- **Only write inside your card's `Owns` paths.** Root files (`Cargo.toml`,
  `Cargo.lock`, `README.md`, `TASKS.md`, `docs/**`, `AGENTS.md`) and sibling
  crates are read-only for cards.
- **Do not edit `Cargo.toml` files.** Dependencies are frozen by the
  integrator. Solve with the dependencies you were given, or report a blocker.
- **No `unsafe`.** Put `#![forbid(unsafe_code)]` at the top of every `lib.rs`.
- **No panics on user input.** Return a public error type instead. `unwrap` and
  `expect` are allowed only in tests and on values that cannot fail.
- **No placeholder code.** Every public item is implemented and covered by
  tests. Do not ship `todo!()` or stubs.
- **Tests are the proof.** Put focused tests in the crate (`tests/*.rs` or
  `#[cfg(test)]` modules). Assert exact values from the Python package's
  documented behaviour and from the contract. At least one runnable doctest in
  the crate-level docs.
- **Format and lint clean.** Run `cargo fmt -p <crate>`, clippy with
  `-D warnings`, and the crate's tests before you report.
- **No new dependencies, no network at build or test time.** Work with the
  frozen manifest. Crate README must follow the workspace README contract:
  title, one-line purpose, `**Ports:** <package>`, install/path snippet,
  quick-start Rust example, API table, behaviour notes and divergences, limits,
  tests command and MIT license.

## Commands

Rust lives in `$HOME/.cargo/bin`. Use a private target dir so parallel cards do
not block each other:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd <workspace root>
CARGO_TARGET_DIR=/tmp/py-target/<card-id> cargo test -p <crate> --all-features --locked --offline
CARGO_TARGET_DIR=/tmp/py-target/<card-id> cargo clippy -p <crate> --all-targets --all-features --locked --offline -- -D warnings
cargo fmt -p <crate>
```

`--locked --offline` is required for card checks. It proves the frozen
manifests and lockfile are enough.

## Report format

- Files changed (paths).
- Commands run with exit codes and test counts.
- What you did not verify.
- Any blocker or contract ambiguity you hit.
- Work alone: you cannot spawn subagents.
