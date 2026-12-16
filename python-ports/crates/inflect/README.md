# inflect

English word inflections: pluralize, singularize, camelize, underscore,
humanize, titleize, tableize, classify, ordinalize and parameterize.

**Ports:** inflection (PyPI: `inflection`)

A Rust port of the Python `inflection` package (0.6.1 rule tables), itself a
port of Ruby on Rails' inflector. Free functions, no global state, no
dependencies beyond `deunicode` for transliteration.

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
inflect = { path = "../python-ports/crates/inflect" }
```

Dependencies: `deunicode` (transliteration).

## Quick start

```rust
use inflect::{
    camelize, classify, dasherize, humanize, ordinalize, parameterize, pluralize,
    singularize, tableize, titleize, underscore,
};

fn main() {
    assert_eq!(pluralize("person"), "people");
    assert_eq!(singularize("categories"), "category");
    assert_eq!(camelize("active_record/errors", true), "ActiveRecord::Errors");
    assert_eq!(underscore("HTMLTidy"), "html_tidy");
    assert_eq!(dasherize("puni_puni"), "puni-puni");
    assert_eq!(humanize("author_id"), "Author");
    assert_eq!(titleize("x-men: the last stand"), "X Men: The Last Stand");
    assert_eq!(tableize("fancyCategory"), "fancy_categories");
    assert_eq!(classify("admin/posts"), "Admin::Post");
    assert_eq!(ordinalize("21"), "21st");
    assert_eq!(parameterize("Café Münster", "_"), "cafe_munster");
}
```

## API

| Function | Purpose |
|---|---|
| `pluralize(word) -> String` | Plural form; uncountables and empty input are unchanged |
| `singularize(word) -> String` | Singular form; inverse of the plural rules |
| `camelize(word, uppercase_first_letter) -> String` | CamelCase; `/` becomes `::`; spaces act like underscores |
| `underscore(word) -> String` | snake_case; `::` becomes `/`; `-` becomes `_` |
| `dasherize(word) -> String` | Replaces `_` with `-` |
| `humanize(word) -> String` | Strips surrounding `_`, trailing `_id`; underscores to spaces; first letter upper |
| `titleize(word) -> String` | Title Case phrase (`-`, `_` become spaces, `:` is kept) |
| `tableize(class_name) -> String` | `pluralize(underscore(name))` |
| `classify(table_name) -> String` | `camelize(singularize(name), true)` |
| `ordinalize(input) -> String` | Appends `st`/`nd`/`rd`/`th` to trailing ASCII digits |
| `parameterize(input, separator) -> String` | URL-friendly slug with the given separator |

## Behaviour

- **Order of rules.** Irregular pairs come first, in this order: `foot`,
  `mongoose`, `goose`, `zombie`, `cow`, `move`, `sex`, `child`, `human`,
  `man`, `person`. Examples: `person`/`people`, `man`/`men`, `human`/`humans`,
  `child`/`children`, `sex`/`sexes`, `move`/`moves`, `cow`/`kine`,
  `zombie`/`zombies`, `goose`/`geese`, `mongoose`/`mongooses`, `foot`/`feet`.
- **Regular plural rules** follow the upstream table: `quiz` -> `quizzes`;
  `ox` -> `oxen`; `mouse`/`louse` -> `mice`/`lice`; `matrix`, `vertex`,
  `index` -> `matrices`, `vertices`, `indices`; `x`, `ch`, `ss`, `sh` add
  `es`; consonant + `y` -> `ies`; `hive` adds `s`; `lf`/`rf` -> `lves`/`rves`;
  `fe` (not `ffe`) -> `ves`; `sis` -> `ses`; `tum`/`ium` -> `ta`/`ia`; `ta`/`ia`
  stay; `buffalo`/`potato`/`tomato` add `oes`; `bus` -> `buses`; `alias`,
  `status`, `bias`, `atlas`, `gas` (and `_gas`) add `es`; `octopus`/`virus` ->
  `octopi`/`viri`; `axis`/`testis` -> `axes`/`testes`; words already ending in
  `s` stay stable; everything else adds `s`.
- **Regular singular rules** mirror those: `databases`, `quizzes`, `matrices`,
  `vertices`/`indices`, `passersby`, `oxen` (prefix match),
  `aliases`/`statuses`/
  `biases`/`atlases`/`gases`, `octopi`/`viri`, `axis`/`axes`, `crisis`/`testis`
  forms, `shoes`, `oes` -> `o`, `buses`, `mice`/`lice`, `xes`/`ches`/`sses`/
  `shes`, `movies`, `series`, consonant + `ies` -> `y`, `reserves`, `lves`/
  `rves` -> `lf`/`rf`, `tives`, `hives`, other `ves` -> `fe`, `thesis`/
  `synopsis`/`prognosis`/`parenthesis`/`diagnosis`/`basis`/`analysis` forms,
  `ta`/`ia` -> `tum`/`ium`, `news`, `ss` stays, final `s` drops.
- **Case.** Matched letters keep their original case and inserted letters are
  lowercase, matching the case-insensitive regex substitutions upstream.
  `Person` -> `People`, `City` -> `Cities`, `CAT` -> `CATs`.
- **Uncountables:** `equipment`, `fish`, `information`, `jeans`, `money`,
  `pasta`, `rice`, `series`, `sheep`, `species`, `diabetes`, `police`, `news`.
  They are returned unchanged (in their original case) by both functions.
- **`ordinalize`** works on strings: it finds the trailing run of ASCII digits
  and appends the suffix (`abc1` -> `abc1st`, `abc` -> `abc`, `-11` -> `-11th`).
  `11`, `12`, `13` (mod 100) take `th`; otherwise `1`/`2`/`3` take
  `st`/`nd`/`rd`.
- **Pinned examples:**
  - `camelize("active_record", true) == "ActiveRecord"`
  - `camelize("active_record", false) == "activeRecord"`
  - `camelize("active_record/errors", true) == "ActiveRecord::Errors"`
  - `camelize("active record", true) == "ActiveRecord"`
  - `underscore("ActiveRecord::Errors") == "active_record/errors"`
  - `underscore("HTMLTidy") == "html_tidy"`,
    `underscore("SSLError") == "ssl_error"`
  - `humanize("employee_salary") == "Employee salary"`,
    `humanize("author_id") == "Author"`, `humanize("_id") == "Id"`
  - `titleize("man from the boondocks") == "Man From The Boondocks"`,
    `titleize("x-men: the last stand") == "X Men: The Last Stand"`,
    `titleize("raiders_of_the_lost_ark") == "Raiders Of The Lost Ark"`
  - `tableize("RawScaledScorer") == "raw_scaled_scorers"`,
    `tableize("egg_and_ham") == "egg_and_hams"`,
    `tableize("fancyCategory") == "fancy_categories"`
  - `classify("egg_and_hams") == "EggAndHam"`, `classify("posts") == "Post"`,
    `classify("admin/posts") == "Admin::Post"`
  - `parameterize("Donald E. Knuth", "-") == "donald-e-knuth"`,
    `parameterize("Café Münster", "_") == "cafe_munster"`

## Divergences from the Python package

- `humanize("_id")` returns `"Id"`: surrounding underscores are stripped before
  the trailing `_id` check. Upstream returns an empty string for `"_id"`.
- `camelize` treats spaces as underscores and maps `/` to `::` (Rails-style).
  Upstream `inflection` 0.6.1 leaves spaces and `/` alone.
- `underscore` maps `::` to `/` (Rails-style); upstream 0.6.1 only converts
  `-` to `_`.
- `humanize` lowercases non-ASCII letters too. `titleize` does not treat an
  apostrophe as a word break (`don't stop` -> `Don't Stop`), while upstream's
  regex gives `Don'T Stop`, and digits keep ordinal suffixes lowercase
  (`2ND PART` -> `2nd Part`).
-   `parameterize` transliterates with `deunicode` instead of Python's NFKD/ASCII
  stripping, so it handles more scripts (`ß` -> `ss`, `Æ` -> `AE`), and it
  treats every non-alphanumeric run (including `-` and `_`) as a separator.
  Leading and trailing separator text is trimmed literally, so an alphanumeric
  separator also trims matching slug letters at the edges: `parameterize(" a ",
  "a")` is `""` and `parameterize("xray", "x")` is `"ray"`.
- `police` and `news` are treated as uncountable in both directions (upstream
  pluralizes `police` to `polices`). `data` is not uncountable: pluralizing
  `data` keeps `data` through the regular rule, and singularizing gives `datum`.
- `ordinalize` takes `&str` and suffixes the trailing digits; the upstream
  `ordinalize(number)` and `ordinal(number)` take integers.

## Limits

- English only. No locale data, no custom rule registration, no global
  registry.
- Faithful to the upstream suffix tables: words outside the irregular list are
  inflected by suffix rules only. For example, `leaf`/`leaves` is not a listed
  irregular, and generic words ending in `z` other than `quiz` just add `s`.
- No `unsafe` code (`#![forbid(unsafe_code)]`) and no panics on any `&str`
  input, including empty strings and multi-byte UTF-8.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/inflect cargo test -p inflect --all-features --locked --offline
```

The suite (19 integration tests plus 12 doctests) covers regular and irregular
plurals and singulars, uncountables, case preservation, round trips,
`camelize`, `underscore`, `dasherize`, `humanize`, `titleize`, `tableize`,
`classify`, `ordinalize` and `parameterize`, including multi-byte and
multi-character separators.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/inflect
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/inflect
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/inflect-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
