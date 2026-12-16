# wizard

In-memory wizard step tracking for Rust, shaped like the [`wicked`](https://github.com/zombocom/wicked) gem. Keep an ordered list of steps, walk forward and back, jump to any step, record first visits and mark the wizard finished without a controller or database.

**Ports:** the `wicked` gem.

Part of `rails-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
wizard = { path = "crates/wizard" }
```

Dependencies: none.

## Quick start

```rust
use wizard::Wizard;

let mut wizard = Wizard::new(&["address", "payment", "review"]).unwrap();
assert_eq!(wizard.current(), "address");
assert_eq!(wizard.position(), (1, 3));

assert_eq!(wizard.next().unwrap(), "payment");
assert_eq!(wizard.go_to("review").unwrap(), "review");
assert_eq!(wizard.visited(), vec!["address", "payment", "review"]);

wizard.finish().unwrap();
assert!(wizard.is_finished());
```

## API

| Item | Behaviour |
|---|---|
| `Wizard::new(&[step])` | Trim names, reject empty or duplicate names, start on step 0. |
| `steps()` | All step names in order. |
| `current()`, `current_index()`, `position()` | Current name, zero-based index and one-based `(position, total)`. |
| `step_index(name)`, `len()`, `is_empty()` | Lookup helpers; `is_empty()` is always `false`. |
| `next()`, `previous()` | Move one step and return the new name, or a typed error at the end or when finished. |
| `next_step()`, `previous_step()` | Peek at the adjacent name without changing state (`Option<&str>`). |
| `go_to(name)` | Jump to any known step. Trims the argument; unknown names return `UnknownStep`. |
| `visited()` | Names of steps in first-visit order, without duplicates. |
| `is_first()`, `is_last()`, `is_finished()` | State checks. |
| `finish()` | Mark finished; valid only on the last step. |
| `restart()` | Go back to step 0, clear `finished` and reset `visited` to the first step. |

## Behaviour notes

- **Step names** are trimmed once during construction. `" address "` and `"address"` collide and produce `DuplicateStep`. Empty or whitespace-only names produce `EmptyStep`; an empty list produces `EmptySteps`.
- **A wizard always has at least one step.** `next_step()` and `previous_step()` return `None` at the ends. A single-step wizard is immediately on both the first and last step and can call `finish()`.
- **Visits** are recorded whenever navigation lands on a step: `next`, `previous` and `go_to` all add the destination to `visited` in first-visit order, without duplicates. A jump forward can therefore skip steps; moving back with `previous` records each skipped step as it is reached. Revisiting a step does not add a second entry.
- **Finish state** is one-way until `restart()`: after `finish()`, `next`, `previous`, `go_to` and `finish` return `AlreadyFinished`. `is_last()` still reports the current step.
- **Lookup and visit tracking.** Construction checks duplicate names with a hash map, `step_index` and `go_to` use the same map, and visited steps use a flag vector with a separate first-visit order list.
- **Errors are values.** `WizardError` implements `Display` and `std::error::Error` and never panics on bad step names or out-of-order calls.

## Divergences and limits

- No HTTP controller, redirects, sessions, flash messages or response rendering. Wicked's `render_wizard`, `next_wizard_path`, `previous_wizard_path` and `jump_to` map to the state operations here; the caller handles routes.
- No database-backed state, ActiveRecord integration or per-step validation callbacks. Keep form values in your own struct next to the `Wizard`.
- Step names are plain strings, not model attributes or URL segments.
- `visited` is first-visit order, not a browser-style back stack. `previous()` always moves to the previous step in the declared list, and `restart()` clears the history.
- No URL building, query parameters or nested wizards.

## Tests

```sh
cargo test -p wizard --all-features --locked --offline
```

The suite covers constructor validation, trimmed step lookup, forward and back navigation, peeking, jumps, skipped steps reached with `previous`, duplicate visits, restart after partial navigation, finish rules, stable error display messages and single-step wizards. The doctest compiles the quick-start flow.

## License

MIT.

[port-repo]: https://github.com/Bindles/wizard
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/wizard
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/wizard-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
