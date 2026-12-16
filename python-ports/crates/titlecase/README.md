# titlecase

Smart English title casing shaped like Python's `titlecase` 2.4.1: small
words, quotes and punctuation, acronyms, hyphen and slash phrases, line
options and callback overrides.

**Ports:** titlecase (PyPI: `titlecase`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
titlecase = { path = "../python-ports/crates/titlecase" }
```

Dependencies: `regex`.

## Quick start

```rust
use titlecase::{titlecase, Titlecase};

fn main() {
    assert_eq!(
        titlecase("Q&A with steve jobs: 'that's what happens in technology'"),
        "Q&A With Steve Jobs: 'That's What Happens in Technology'"
    );
    assert_eq!(
        titlecase("a-b end-to-end two-not-three/three-by-four/five-and"),
        "A-B End-to-End Two-Not-Three/Three-by-Four/Five-And"
    );
    assert_eq!(
        titlecase("Words with all consonants like cnn are acronyms"),
        "Words With All Consonants Like CNN Are Acronyms"
    );

    let lines = Titlecase::new()
        .preserve_blank_lines(true)
        .apply("one\n\ntwo");
    assert_eq!(lines, "One\n\nTwo");

    let custom = Titlecase::new().small_words(&["foo"]).apply("a foo bar");
    assert_eq!(custom, "A foo Bar");

    let callback = Titlecase::new().apply_with("a simple tcp and udp wrapper", |word, _| {
        if word.eq_ignore_ascii_case("udp") {
            Some("UDP".to_string())
        } else {
            None
        }
    });
    assert_eq!(callback, "A Simple TCP and UDP Wrapper");
}
```

## API

| Item | Description |
|---|---|
| `DEFAULT_SMALL_WORDS` | Default 21-entry small-word list (including `v.` and `vs.`). |
| `Titlecase::new()` | Builder with Python titlecase 2.4.1 defaults (`Default` also works). |
| `.small_words(&[&str])` | Replace the small-word list. Entries lose one trailing period, are ASCII-lowercased, empty entries are ignored and duplicates collapse. An empty list disables small-word lowercasing. |
| `.small_first_last(bool)` | Capitalize small words at line start and end. Default `true`. |
| `.preserve_blank_lines(bool)` | Keep empty lines instead of collapsing line breaks. Default `false`. |
| `.normalise_space_characters(bool)` | Turn whitespace separators into ASCII spaces. Default `false`. |
| `.apply(&str) -> String` | Titlecase text with the configured options. |
| `.apply_with(&str, callback)` | Titlecase with `Fn(&str, bool) -> Option<String>` overrides. |
| `titlecase(&str) -> String` | Free function using default options. |

## Behaviour

The token pipeline follows Python `titlecase` 2.4.1 in order:

1. Call the callback for each raw token with `(word, all_caps)`; `all_caps`
   is true only when the whole line has no lowercase letters and false on
   mixed-case lines. A non-empty `Some` result is immutable: it is kept
   verbatim and skips later token casing and the first/last edge rules. `Some("")` falls through. The
   line-level subphrase pass still runs after assembly, as in Python (a
   callback-preserved `apple` after `"x: "` becomes `"X: Apple"`).
2. All-caps initials with periods (`U.S.`, `A.B.`) stay unchanged.
3. Apostrophe-second words (`o'reilly`, `l'grange`, `d'artagnan`) uppercase
   the letter after the apostrophe. The first letter is lowercased unless it
   is a vowel (`a e i o u`), which is uppercased.
4. `Mc` / `mc` / `MC` prefixes with at least two following characters become
   `Mc` plus a recursively title-cased remainder (`mccay -> McCay`).
5. `mr`, `mrs`, `ms`, `dr` (any ASCII case) get an uppercase first character.
6. Words with an inline letter-dot-letter sequence (`example.com`,
   `http://foo.com`) stay unchanged. Mixed-case words with an uppercase letter
   after a letter (`iTunes`, `PPPoE`) stay unchanged unless the line is all
   caps; titles with periods are handled before this check.
7. Whole-token small words are lowercased.
8. Words containing `/` (except `//`) are split on `/` and each part is
   recursively title-cased with edge capitalization off.
9. Words containing `-` are split on `-` and each part is recursively
   title-cased with edge capitalization off.
10. If the line is all caps, lowercase the word first. Then, on any line,
    words longer than 2 characters made only of ASCII consonants (not
    `a e i o u y`) become uppercase acronyms (`cnn -> CNN`, `tcp -> TCP`,
    `udp -> Udp`).
11. Otherwise the first Unicode letter after leading punctuation is
    uppercased; tokens beginning with a digit are left alone (`2lmc`).

After a line is assembled, `small_first_last` (default `true`) capitalizes a
leading small word after punctuation (`'by -> 'By`) and a trailing small word
with optional one punctuation character (`of` -> `Of`). Callback-returned
immutable tokens are skipped by those two first/last rules.

Independently of `small_first_last`, the line-level `SUBPHRASE` pass runs on
the assembled line as in Python: after one of `: . ; ? ! - – ‒ — ―` plus one
ASCII space, a lowercase small-word prefix is capitalized (`"foo: a bar"`
becomes `"Foo: A Bar"` even with `small_first_last(false)`). Matching is
case-sensitive, so `"x: TOKYO"` and `"v. AT&T"` stay unchanged.

Pinned examples:

| Input | Output |
|---|---|
| `"Q&A with steve jobs: 'that's what happens in technology'"` | `"Q&A With Steve Jobs: 'That's What Happens in Technology'"` |
| `"a title and/or string"` | `"A Title and/or String"` |
| `"a-b end-to-end two-not-three/three-by-four/five-and"` | `"A-B End-to-End Two-Not-Three/Three-by-Four/Five-And"` |
| `"Starting Sub-Phrase With a Small Word: a Trick, Perhaps?"` | `"Starting Sub-Phrase With a Small Word: A Trick, Perhaps?"` |
| `"Words with all consonants like cnn are acronyms"` | `"Words With All Consonants Like CNN Are Acronyms"` |
| `"iTunes should be unmolested"` | `"iTunes Should Be Unmolested"` |
| `"my name is o'reilly"` | `"My Name Is O'Reilly"` |
| `"mac mc MAC MC machine"` | `"Mac Mc MAC MC Machine"` |
| `"this v. that"` | `"This v. That"` |
| `"this is http://foo.com"` | `"This Is http://foo.com"` |
| `"Mr mr Mrs Ms Mss Dr dr , Mr. and Mrs. Person"` | `"Mr Mr Mrs Ms MSS Dr Dr , Mr. And Mrs. Person"` |
| `"EL NIÑO A ARRIVÉ HIER"` | `"El Niño a Arrivé Hier"` |
| `"x: TOKYO"` | `"X: TOKYO"` |
| `"v. AT&T"` | `"V. AT&T"` |
| `"x: AT&T"` | `"X: AT&T"` |

Line and whitespace options:

- With `preserve_blank_lines(false)` (default), runs of `\r` or `\n` collapse
  to one `\n`; leading and trailing empty pieces are kept, so
  `"Line number one\n\nand Line three\n"` becomes
  `"Line Number One\nAnd Line Three\n"`.
- With `preserve_blank_lines(true)`, `\r\n` normalises to `\n` and every line
  break is kept: the same input becomes
  `"Line Number One\n\nAnd Line Three\n"`.
- With `normalise_space_characters(true)`, processed word tokens are joined
  with single ASCII spaces, including the empty tokens Python keeps between
  adjacent whitespace characters. Thus `"text\twith\ttabs"` becomes
  `"Text With Tabs"`, while `"a  b"` becomes `"A  B"` and
  `"  a  b  "` becomes `"  a  B  "`. With false, original tabs and NBSP
  characters are preserved.

## Divergences and limits

- This port is infallible and has no error type; it never panics on user
  input.
- Small-word matching compares whole tokens ASCII case-insensitively after
  trimming one trailing `.` from both the token and each list entry. The
  default list still includes both `v`/`v.` and `vs`/`vs.`, so all four forms
  match. Custom small-word lists are literal lists, not regular expressions
  like Python's `set_small_word_list` argument.
- Unicode letter properties (`\p{L}`, `\p{Lu}`) are used for initials,
  inline periods, uppercase-elsewhere, apostrophe-second and first-letter
  capitalization. The `regex.PUNCT` character set is reproduced, including
  curly quotes, en/em dashes, brackets, backslash and underscore; right curly
  quotes (`”`, `’`) are not in the Python punctuation set and are not treated
  as leading punctuation here either.
- `normalise_space_characters(true)` reproduces Python's join behaviour, so
  it does not trim leading/trailing whitespace or merge existing empty tokens.
- Blank-line handling normalises `\r\n` to a single line break when
  `preserve_blank_lines(true)` is enabled; Python's character-class split
  treats `\r\n` as two separate breaks.
- The CLI, input/output files and abbreviation word-list file loader
  (`create_wordlist_filter_from_file`) are not ported; use `apply_with` for
  custom overrides.
- Small-word edge capitalization and SUBPHRASE capitalization use Unicode
  casing of the matched small word; non-ASCII custom entries are compared
  with ASCII case-insensitivity only, as specified by the API. SUBPHRASE
  itself matches only lowercase tokens, like Python's case-sensitive regex.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/titlecase cargo test -p titlecase --all-features --locked --offline
```

The suite covers every pinned output, all builder options, callback overrides
and immutability, custom small-word list normalisation, mixed-case callback
flags, quotes and punctuation, Unicode, mixed whitespace normalisation,
blank-line modes, odd inputs and idempotence.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/titlecase
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/titlecase
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/titlecase-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
