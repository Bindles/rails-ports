# num2words

Convert numbers to words and ordinals in English, French, German and Spanish.

**Ports:** num2words (PyPI: `num2words`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
num2words = { path = "../python-ports/crates/num2words" }
```

Dependencies: `thiserror`.

## Quick start

```rust
use num2words::{num2words, Form, Lang, Num2Words};

fn main() {
    assert_eq!(Num2Words::new(42).to_words().unwrap(), "forty-two");
    assert_eq!(
        num2words(42, Lang::Fr, Form::Cardinal).unwrap(),
        "quarante-deux"
    );
    assert_eq!(
        num2words(42, Lang::En, Form::Ordinal).unwrap(),
        "forty-second"
    );
    assert_eq!(
        num2words(42, Lang::En, Form::OrdinalNum).unwrap(),
        "42nd"
    );
    assert_eq!(
        num2words(100, Lang::Es, Form::Ordinal).unwrap(),
        "centésimo"
    );
}
```

## API

| Item | Description | Example |
|---|---|---|
| `Lang` | Output language: `En`, `Fr`, `De`, `Es` | `Lang::parse("fr_FR")` -> `Ok(Lang::Fr)` |
| `Lang::parse(tag)` | Parses `en`/`en_US`/`en_GB`, `fr`/`fr_FR`, `de`/`de_DE`, `es`/`es_ES` (case-insensitive, `-` or `_`) | `"FR-fr"` -> `Lang::Fr` |
| `Lang::code()` | Returns `"en"`, `"fr"`, `"de"` or `"es"` | `Lang::De.code()` -> `"de"` |
| `Form` | `Cardinal`, `Ordinal`, `OrdinalNum` | `Form::OrdinalNum` |
| `Num2WordsError` | `UnsupportedLanguage`, `OutOfRange`, `InvalidOrdinal` | `OutOfRange(1_000_000_000_000)` |
| `Num2Words` | Builder: `new(value)`, `lang(lang)`, `form(form)`, `to_words()`; defaults to English cardinal | `Num2Words::new(21).lang(Lang::Fr).to_words()` -> `"vingt et un"` |
| `num2words(value, lang, form)` | Free function with the same conversion | `num2words(101, Lang::En, Form::Ordinal)` -> `"one hundred and first"` |

## Behaviour notes

The supported integer range is `-999_999_999_999..=999_999_999_999`.
Cardinals accept negatives and prepend the language minus word (`minus `,
`moins `, `minus `, `menos `). Ordinals and ordinal numerals accept
`0..=999_999_999_999`; negative ordinals return `InvalidOrdinal`. Values
outside the magnitude range return `OutOfRange`. There is no float or
currency conversion.

- **English** uses short scale `thousand`, `million`, `billion`, hyphens for
  tens (`forty-two`), `and` between hundreds and a small remainder (`one
  hundred and one`) and `and` before a remainder below 100 after a scale
  (`one thousand and one`, `one million and one`). Larger chunks are separated
  by commas (`one thousand, two hundred and thirty-four`). Ordinals replace
  the last word (`one -> first`, `eight -> eighth`, `twelve -> twelfth`,
  `twenty -> twentieth`, others add `th`). Ordinal numerals append the last
  two letters of the ordinal (`1st`, `2nd`, `3rd`, `4th`, `42nd`, `111th`).
- **French** follows the upstream patterns: `21` and `71` use `et`
  (`vingt et un`, `soixante et onze`), `80` is `quatre-vingts` and loses its
  `s` before another number (`quatre-vingt-un`) or `mille` (`quatre-vingt
  mille`), while `200` is `deux cents` and becomes `deux cent un` before a
  remainder (`deux cent mille` before `mille`). `mille` is invariant; `million`
  and `milliard` take `s` in the plural (`deux millions`, `deux milliards`,
  `deux cents millions`). Ordinals use `premier` for 1, replace final `cinq` /
  `neuf` with `cinquième` / `neuvième`, otherwise drop a final `e` and append
  `ième` (matching upstream, including `zéroième` and `quatre-vingtsième`).
  Ordinal numerals are `1er` and `{value}me` otherwise.
- **German** writes numbers as one word below a million
  (`einundzwanzig`, `einhunderteins`, `eintausendeins`) and uses the scale
  nouns `Million` / `Milliarde` with spaces (`eine Million`, `zwei Millionen`,
  `eine Milliarde`, `zwei Milliarden`). `100` is `einhundert`, `1000`
  `eintausend`, and the ordinal exceptions produce `hundertste`,
  `tausendste`, `millionste` and `milliardste` without spaces or `eine`.
  Ordinal numerals are `{value}.`.
- **Spanish** uses `veintiuno` through `veintinueve`, `y` for tens plus a unit
  (`treinta y uno`), `cien` alone but `ciento` with a remainder (`ciento
  uno`), and the irregular hundreds `quinientos`, `setecientos`,
  `novecientos` (`doscientos`, `cuatrocientos`, etc. otherwise). `mil` is
  invariant; `un millón` / `dos millones` and `mil millones` cover larger
  values. Upstream's `21000 -> veintiuno mil` behaviour is preserved.
  Ordinals use `primero` through `décimo`; 11–29 concatenate (`decimoprimero`,
  `vigesimoprimero`, with `vigesimo` unaccented), 30–100 split on spaces
  (`trigésimo primero`), and 1000 and above use `milésimo`, `millonésimo`,
  `billonésimo`. `0` has an empty ordinal word, matching upstream. Ordinal
  numerals are `{value}º` (U+00BA).

## Divergences from num2words

- Only four languages are implemented: English, French, German and Spanish.
- Only integer conversion is implemented: `Cardinal`, `Ordinal` and
  `OrdinalNum`. There are no `Year`, currency, float/decimal or gender
  helpers.
- Language tags are limited to the base tags and the pinned regional tags
  listed above; other English/French/German/Spanish regions are not accepted.
- Range is deliberately capped at `999_999_999_999` so results use the
  `billion` / `milliard` / `Milliarde` / `mil millones` scale and do not need
  long-scale names above `10^9`.
- Upstream quirks are kept for compatibility: Spanish `21000 -> veintiuno
  mil`, Spanish ordinal `0 -> ""`, French `80 -> quatre-vingtsième`, and
  German `101 -> einhunderterste`.

## Limits

- Integers are `i64`; magnitudes above `999_999_999_999` return
  `Num2WordsError::OutOfRange`.
- Ordinal forms reject negative values with
  `Num2WordsError::InvalidOrdinal`.
- `Lang::parse` rejects unknown tags with
  `Num2WordsError::UnsupportedLanguage` and never panics.
- Output is UTF-8 Rust `String`; it uses the exact accented characters and
  `º` shown in the examples.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/num2words cargo test -p num2words --all-features --locked --offline
```

The suite covers language parsing, builder defaults, pinned cardinals and
ordinals in all four languages, boundaries, negatives, zero ordinals,
ordinal numerals, range errors and invalid-ordinal errors. It also scans a
cross-language grid of cardinal and ordinal values to check that every output
is non-empty (except the documented Spanish zero ordinal), trimmed and free of
double spaces.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/num2words
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/num2words
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/num2words-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
