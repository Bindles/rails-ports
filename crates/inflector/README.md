# inflector

ActiveSupport-style English inflections for Rust: pluralize, singularize,
camelize, underscore, humanize, parameterize and friends, with no global state.

**Ports:** `ActiveSupport::Inflector` (the English inflections shipped with
Rails).

Part of [`rails-ports`](../../README.md) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
inflector = { path = "crates/inflector" }
```

## Quick start

```rust
use inflector::{camelize, classify, parameterize, pluralize, singularize, underscore};

assert_eq!(pluralize("category"), "categories");
assert_eq!(pluralize("salesperson"), "salespeople");
assert_eq!(singularize("matrices"), "matrix");
assert_eq!(camelize("active_record/errors"), "ActiveRecord::Errors");
assert_eq!(underscore("ActiveRecord::Errors"), "active_record/errors");
assert_eq!(classify("admin/posts"), "Admin::Post");
assert_eq!(parameterize("Donald E. Knuth", "-"), "donald-e-knuth");
```

## API

| Function | Example | Result |
|---|---|---|
| `pluralize(&str) -> String` | `pluralize("quiz")` | `"quizzes"` |
| `singularize(&str) -> String` | `singularize("quizzes")` | `"quiz"` |
| `camelize(&str) -> String` | `camelize("active_record")` | `"ActiveRecord"` |
| `camelize_lower(&str) -> String` | `camelize_lower("active_record")` | `"activeRecord"` |
| `underscore(&str) -> String` | `underscore("SSLError")` | `"ssl_error"` |
| `humanize(&str) -> String` | `humanize("author_id")` | `"Author"` |
| `titleize(&str) -> String` | `titleize("raiders_of_the_lost_ark")` | `"Raiders Of The Lost Ark"` |
| `tableize(&str) -> String` | `tableize("RawScaledScorer")` | `"raw_scaled_scorers"` |
| `classify(&str) -> String` | `classify("admin/posts")` | `"Admin::Post"` |
| `dasherize(&str) -> String` | `dasherize("puni_puni")` | `"puni-puni"` |
| `demodulize(&str) -> String` | `demodulize("ActiveRecord::CoreExt")` | `"CoreExt"` |
| `deconstantize(&str) -> String` | `deconstantize("Net::HTTP")` | `"Net"` |
| `foreign_key(&str) -> String` | `foreign_key("Admin::Post")` | `"post_id"` |
| `parameterize(&str, sep) -> String` | `parameterize("Donald E. Knuth", "-")` | `"donald-e-knuth"` |
| `ordinalize(i64) -> String` | `ordinalize(21)` | `"21st"` |

## Behaviour notes

- **`classify` schema prefixes.** `classify` drops everything through the
  final `.` before singularizing and camelizing, so `"schema.posts"` becomes
  `"Post"` and `"table_prefix.egg_and_hams"` becomes `"EggAndHam"`.
- **Rule set.** The plural/singular rules, irregulars (`person`/`people`,
  `man`/`men`, `child`/`children`, `sex`/`sexes`, `move`/`moves`,
  `zombie`/`zombies`) and uncountables (`equipment`, `information`, `rice`,
  `money`, `species`, `series`, `fish`, `sheep`, `jeans`, `police`, `news`)
  follow Rails' frozen English inflections. Rules are anchored at the end of
  the string, so snake_case input inflects its last word (`"red_ball"` ->
  `"red_balls"`, `"my_analysis"` -> `"my_analyses"`). Uncountables are checked
  at a word boundary: `"my money"` stays unchanged while `"newsletter"` still
  becomes `"newsletters"`.
- **Camel / underscore.** `"::"` and `"/"` map to each other. Acronym runs are
  split like Rails (`"HTMLTidy"` -> `"html_tidy"`, `"SSLError"` ->
  `"ssl_error"`, `"ForceXMLController"` -> `"force_xml_controller"`).
  `camelize_lower` lowercases only the first character of the upper-camel
  result, so `"active_record/errors"` -> `"activeRecord::Errors"`.
- **Humanize / titleize.** `humanize` strips leading underscores and a trailing
  `"_id"`, lowercases, then capitalizes the first letter. `titleize` capitalizes
  word starts but leaves letters after an attached apostrophe/bracket alone
  (`"david's code"` -> `"David's Code"`, `"new name(s)"` -> `"New Name(s)"`,
  `"their (mis)deeds"` -> `"Their (Mis)deeds"`).
- **parameterize.** Transliterates to ASCII with `deunicode`, lowercases, and
  joins runs of ASCII alphanumerics with the separator. Runs of non-alphanumeric
  characters are dropped/replaced, so leading/trailing junk disappears and
  repeats collapse. With an empty separator the runs are joined directly
  (`"foo bar"` -> `"foobar"`).
- **ordinalize.** Handles positive, zero and negative integers; the teens
  11-13 always take `"th"`.

## Divergences from ActiveSupport

- **`parameterize` and `-`/`_`.** Rails keeps `-` and `_` as word characters
  even when a different separator is passed. This crate follows the workspace
  contract: every run of non-alphanumeric characters becomes the separator
  (`parameterize("Allow_Under_Scores", "-") == "allow-under-scores"`). The
  upside is predictable slugs; if you need Rails' exact rule, pre-process the
  input.
- **`parameterize` transliteration.** Rails keeps CJK text and drops it as
  non-alphanumeric; `deunicode` transliterates it to ASCII (for example
  `"日本語"` -> `"ri-ben-yu"`).
- **Case handling.** All-uppercase input gets an all-uppercase replacement
  (`"SEARCH"` -> `"SEARCHES"`) instead of Rails' mixed-case capture result.
  Title-cased input stays title-cased (`"Category"` -> `"Categories"`).
- **No mutable registry.** Custom plurals/singulars, locales, human rules and
  acronyms are not ported; the English defaults are fixed. `constantize` /
  `safe_constantize` are Ruby runtime features and are not applicable.

## Limits kept from Rails

ActiveSupport's rule quirks are inherited rather than patched: `"safe"` ->
`"saves"`, `"human"` -> `"humen"` (the `man`/`men` irregular matches the
suffix), `"leaves"` -> `"leafe"` when singularized, and `"gas"` -> `"ga"` when
singularized.

## Tests

```sh
cargo test -p inflector --all-features --locked --offline
```

16 integration tests (several hundred assertions from the ActiveSupport
inflector test cases plus edge cases for empty input, Unicode words, schema
prefixes and integer limits) plus doctests.

## License

MIT.

[port-repo]: https://github.com/Bindles/inflector
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/inflector
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/inflector-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
