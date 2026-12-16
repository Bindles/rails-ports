# strong-password

Password strength policies for Rust.

**Ports:** the [`strong_password`](https://github.com/bdmac/strong_password) gem:
minimum and maximum length, character classes, common-password rejection,
unique-character, repeated-character and sequential-run checks, with a
deterministic 0–4 score.

Part of `rails-ports` (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
strong-password = { path = "crates/strong-password" }
```

## Quick start

```rust
use strong_password::{PasswordError, PasswordPolicy};

let policy = PasswordPolicy::new();
let score = policy.validate("Correct-Horse-9-Battery").expect("strong password");
assert_eq!(score.value(), 4);

let errors = policy.validate("password").unwrap_err();
assert!(errors.contains(&PasswordError::TooShort { min: 12, actual: 8 }));
assert!(errors.contains(&PasswordError::CommonPassword));
println!("{errors}");
```

Tune the policy with the consuming builder:

```rust
use strong_password::PasswordPolicy;

let policy = PasswordPolicy::new()
    .min_length(10)
    .require_symbol(true)
    .reject_common(false)
    .min_unique_chars(4);

assert!(policy.validate("Correct-Horse-9-Battery").is_ok());
```

## API

| Item | Purpose |
|---|---|
| `PasswordPolicy` | Public policy fields and consuming builder setters: `min_length`, `max_length`, `require_lowercase`, `require_uppercase`, `require_number`, `require_symbol`, `reject_common`, `max_consecutive_repeats`, `reject_sequences`, `min_unique_chars` |
| `PasswordPolicy::new()` / `Default` | Defaults: 12–128 chars, lower/upper/number required, symbol optional, common/sequence checks on, max repeat 3, min unique 6 |
| `PasswordPolicy::validate(&str)` | Collects all failures in contract order, or returns `PasswordScore` |
| `PasswordScore` | Newtype over `u8` (`0..=4`); `value()`, `Display`, ordering |
| `PasswordError` | One failed check: `TooShort { min, actual }`, `TooLong { max, actual }`, `MissingLowercase`, `MissingUppercase`, `MissingNumber`, `MissingSymbol`, `CommonPassword`, `TooFewUniqueChars { min, actual }`, `ConsecutiveRepeat { max }`, `SequentialRun`; `Display` and `std::error::Error` |
| `PasswordErrors` | All failed checks in order; `errors()`, `len()`, `is_empty()`, `contains()`, `Display`, `std::error::Error` |
| `COMMON_PASSWORDS` | Public built-in blocklist (60+ entries) matched exactly after lowercasing |

## Behaviour notes

- Validation order: length (`TooShort` then `TooLong`), missing classes
  (lowercase, uppercase, number, symbol), common password, unique characters,
  consecutive repeat, sequential run. All failures are returned together.
- Length and unique-character counts use Unicode scalar values (`chars()`), not
  UTF-8 bytes.
- A symbol is any character outside ASCII letters and digits. A non-ASCII letter
  therefore counts as a symbol; this is a deliberate simplification.
- Common-password matching lowercases the whole password and compares it
  exactly against `COMMON_PASSWORDS`; substrings such as `MyPassword!2024` are
  not rejected by that check.
- A run of the same character longer than `max_consecutive_repeats` is rejected
  (`0` disables the check). Runs of three are allowed with the default of 3.
- Sequential runs are four or more contiguous ASCII letters (case-insensitive)
  or ASCII digits with step exactly `+1` or `-1`, such as `abcd`, `DCBA`, `1234`
  or `9876`. Mixed classes such as `a1b2` are not flagged; `reject_sequences`
  turns the check off.
- `min_unique_chars(0)` disables the unique-character check; `reject_common(false)`
  turns off the common-password list.
- Score for a passing password, by Unicode length `n` and present class count
  `c` (lowercase, uppercase, digit, symbol): `4` when `n >= 16 && c >= 3`, else
  `3` when `n >= 12 && c >= 3`, else `2` when `n >= 10`, else `1` when `n >= 8`,
  else `0`.

## Divergences and limits

- It is not an entropy estimator, dictionary cracker or breach-list lookup; the
  common list is a small built-in blocklist. Every entry in `COMMON_PASSWORDS`
  is lowercase ASCII so that exact matching after `to_lowercase()` can reach it.
- ASCII letters/digits define the three main classes; Unicode letters count as
  symbols. There are no locale-specific rules.
- No regex or custom predicate hooks; use the public fields or builder setters
  for the provided checks.

## Tests

```sh
cargo test -p strong-password --all-features --locked --offline
```

The suite covers defaults and builders, all class rules, Unicode lengths,
length and repeat boundaries, sequence detection, common-list matching and
invariants, error ordering, score boundaries and error display.

## License

MIT.

[port-repo]: https://github.com/Bindles/strong-password
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/strong-password
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/strong-password-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
