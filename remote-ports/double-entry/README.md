# double-entry

[![CI](https://github.com/Bindles/double-entry/actions/workflows/ci.yml/badge.svg)](https://github.com/Bindles/double-entry/actions/workflows/ci.yml)

An in-memory double-entry ledger with accounts, transfers, lines and running balances, for Rust.

A Rust port of the [`double_entry`](https://github.com/envato/double_entry) gem.
Part of [#rustports](https://github.com/Bindles/bindles#rust-ports-rustports).

Online: [GitHub](https://github.com/Bindles/double-entry) ·
[Docs](https://bindles-rust-ports-7k5h3q.freebuff.site/docs/double-entry) ·
[How and why](https://bindles-rust-ports-7k5h3q.freebuff.site/blog/double-entry-how-and-why) ·
[Map](https://github.com/Bindles/bindles#rust-ports-rustports).

## Status

Version 0.1.0. One crate, no dependencies, tests on stable Rust.
The core is framework-neutral and enables `#![forbid(unsafe_code)]` and
`#![warn(missing_docs)]`.

## Rails to Rust

| double_entry gem | this crate |
| --- | --- |
| `config.define_accounts` | `Config::new().account(...)` |
| `accounts.define(positive_only: true)` | the third argument of `Config::account` |
| `accounts.define(currency: "AUD")` | the currency argument of `Config::account` |
| `config.define_transfers` | `Config::transfer(from, to, code)` |
| `DoubleEntry.account(:savings, scope: user)` | `Account::new("savings", "user:1")` |
| `DoubleEntry.transfer(amount, from:, to:, code:, metadata:)` | `ledger.transfer(TransferRequest::new(...))` |
| `account.balance` | `ledger.balance(&account)` |
| lines table | `ledger.lines(&account)`, `ledger.all_lines()` |
| `Validation::LineCheck` | not ported yet |

## Quick start

```rust
use double_entry::{Account, Config, Ledger, TransferRequest};

let config = Config::new()
    .account("checking", "USD", false)
    .account("savings", "USD", true)
    .transfer("checking", "savings", "deposit");
let mut ledger = Ledger::new(config);
let checking = Account::new("checking", "user:1");
let savings = Account::new("savings", "user:1");

let deposit = TransferRequest::new(500, checking, savings, "deposit")
    .with_metadata("order", "42");
let transfer = ledger.transfer(deposit).expect("transfer");
assert_eq!(transfer.id, 1);
assert_eq!(ledger.balance(&Account::new("savings", "user:1")), Ok(500));
```

## Rules

- Amounts are `i64` minor units, such as cents. A transfer amount must be
  positive.
- A transfer needs a configured source account identifier, destination account
  identifier and business code. Anything else is rejected.
- Source and destination must be different accounts and must use the same
  currency.
- Every accepted transfer writes two lines: a negative line on the source and a
  positive line on the destination. Both carry the running balance after the
  line, the currency, the code and a copy of the metadata.
- A `positive_only` source account refuses a transfer that would make its
  balance negative. Other accounts may go negative.
- Validation, the balance checks and the overflow checks finish before the
  ledger changes. A rejected transfer leaves no line, no balance change and no
  transfer id behind.
- An account with no lines has balance 0. An account identifier missing from
  the configuration gives `LedgerError::UnknownAccount`.
- An empty scope is an unscoped account. Its balance is separate from every
  scoped account.

## API

Build a `Config` with builder calls: `Config::new()`, `account(identifier,
currency, positive_only)`, `transfer(from, to, code)` and `account_def(id)`.
`AccountDef::positive_only()` is the builder form for one account definition.

`Account::new(identifier, scope)` creates a scoped account and
`Account::unscoped(identifier)` creates an account with an empty scope.
`TransferRequest::new(amount, from, to, code)` accepts `with_metadata(key, value)`.

`Ledger` methods:

| Method | Returns | Description |
| --- | --- | --- |
| `new(config)`, `config` | `Ledger`, `&Config` | Create or inspect the ledger. |
| `transfer(request)` | `Result<Transfer, LedgerError>` | Validate, check balances and record two lines. |
| `balance(&account)` | `Result<i64, LedgerError>` | Running balance; configured accounts with no lines are 0. |
| `lines(&account)` | `Vec<&Line>` | That account's lines in recording order, read from a per-account index. |
| `all_lines`, `transfers` | `&[Line]`, `&[Transfer]` | Every line or transfer in order. |

`Transfer` and `Line` expose the fields listed above. `LedgerError` covers
`InvalidAmount`, `SameAccount`, `UnknownAccount`, `TransferNotAllowed`,
`CurrencyMismatch`, `InsufficientFunds` and `Overflow`; it implements
`Display` and `std::error::Error`.

## Limits

- The ledger lives in memory. There is no database schema, migration, SQL
  adapter, persistence or account-balance cache.
- `&mut self` on `transfer` serializes writers inside one process. There is no
  `lock_accounts` block and no multi-process locking.
- Metadata values are strings, not JSON arrays. There is no line check,
  account fixer or reconciliation job yet.
- Refunds, reversals and scheduled transfers are not ported.

## Roadmap

- Axum and Iron adapters around the ledger core.
- A persistent adapter card and `Validation::LineCheck` on the port board.

## Tests

```sh
cargo test
```

CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`
and `cargo test --all-features` on every push.

## License

MIT.
