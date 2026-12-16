# public-suffix

Public Suffix List domain parsing for Rust, shaped like the Ruby
[`public_suffix`](https://github.com/weppos/publicsuffix-ruby) gem.

**Ports:** `public_suffix` (the Ruby
[`public_suffix`](https://github.com/weppos/publicsuffix-ruby) gem).

Part of [`rails-ports`](../../README.md) (0.1.0).

It splits a host name into the parts the gem exposes — `tld` (public suffix),
`sld`, `trd` / `subdomain`, and the registrable `domain` — using the real
[Public Suffix List](https://publicsuffix.org) (ICANN and PRIVATE sections),
with wildcard rules (`*.ck`), exception rules (`!www.ck`) and the implicit `*`
fallback.

The list is vendored at `data/public_suffix_list.dat` (snapshot
`2026-12-13_18-26-49_UTC`, commit `52389f110536e0a394bb64e93ed532183506f2da`)
and parsed once with `LazyLock`, so no network access happens at build or run
time.

## Quick start

```rust
use public_suffix::Domain;

let d = Domain::parse("www.example.co.uk").unwrap();
assert_eq!(d.name(), "www.example.co.uk");
assert_eq!(d.tld(), "co.uk");
assert_eq!(d.sld(), "example");
assert_eq!(d.trd(), "www");
assert_eq!(d.domain(), Some("example.co.uk"));
assert!(!d.is_public_suffix());

let suffix = Domain::parse("co.uk").unwrap();
assert_eq!(suffix.domain(), None);
assert!(suffix.is_public_suffix());

assert_eq!(public_suffix::public_suffix_of("a.b.unknown").unwrap(), "unknown");
```

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
public-suffix = { path = "crates/public-suffix" }
```

No network access at build or run time; the list is compiled in.

## API

| Item | Behaviour |
|---|---|
| `Domain::parse(input)` / `FromStr` | Trim, strip one trailing dot, lowercase, convert Unicode to ASCII/punycode via `idna` (UTS #46), validate, resolve the suffix. |
| `domain.name()` | Normalized host: ASCII/punycode, lowercase, no trailing dot. |
| `domain.tld()` | Public suffix, e.g. `com`, `co.uk`, `blogspot.com`, `www.ck`. |
| `domain.sld()` | Registrable label before the suffix, or `""` when the host is itself a public suffix. |
| `domain.trd()` / `domain.subdomain()` | Leading labels before `sld.tld` joined by `.`, or `""`. |
| `domain.domain()` | `Some(sld.tld)` (registrable domain), or `None` when the host is itself a public suffix. |
| `domain.is_public_suffix()` | `domain().is_none()`. |
| `public_suffix_of(host)` | Convenience returning the public suffix as `String`. |
| `PublicSuffixError` | `Empty`, `InvalidLabel`, `LabelTooLong`, `DomainTooLong`, `InvalidCharacters`, `Idna` (implements `Error` and `Display`). |
| `FromStr`, `Display`, `Clone`, `PartialEq`, `Eq`, `Hash` | `Domain` parses with `str::parse` and displays its normalized name; normalized domains compare and hash by name. |

All accessors return slices of the normalized name, so
`name == [trd "."] sld "." tld` whenever `trd` and `sld` are non-empty.

## Behaviour notes

- **Rule algorithm** follows the PSL specification: match exact, wildcard
  (`*.foo`) and exception (`!bar.foo`) rules; an exception rule wins, otherwise
  the matching rule with the most labels wins, otherwise the implicit `*` rule
  (the last label) applies. Exception rules have their leftmost label removed
  before the suffix is taken (`!www.ck` leaves `ck`).
- **Wildcard example**: `foo.ck` is itself a public suffix (`tld = foo.ck`,
  `domain = None`); `a.foo.ck` has `tld = foo.ck`, `sld = a`, `domain =
  a.foo.ck`. With the exception `!www.ck`, `www.ck` is registrable (`tld = ck`,
  `sld = www`, `domain = www.ck`) and `sub.www.ck` has `trd = sub`.
- **ICANN + PRIVATE**: both sections are loaded into one rule set, so
  `foo.blogspot.com` has suffix `blogspot.com` (a private suffix).
- **Unicode**: hosts are converted with `idna::domain_to_ascii` (UTS #46) and
  stored as ASCII punycode. Unicode rules in the list (`公司.cn`,
  `中国`, `aéroport.ci`, …) are normalized the same way when the list is
  loaded, so they match. `www.食狮.公司.cn` normalizes to
  `www.xn--85x722f.xn--55qx5d.cn`.
- **Hosts that are public suffixes** parse successfully: `tld` is the suffix,
  `sld` is `""`, `domain()` is `None`, `is_public_suffix()` is true. Single
  label hosts such as `localhost` work the same way via the implicit `*` rule.

## Errors and validation

`Domain::parse` trims surrounding input, strips one trailing dot, lowercases
ASCII labels, converts non-ASCII names with UTS #46 (`idna::domain_to_ascii`)
and rejects invalid hosts without panicking:

```rust
use public_suffix::{Domain, PublicSuffixError};

assert_eq!(Domain::parse(""), Err(PublicSuffixError::Empty));
assert_eq!(
    Domain::parse("a..example.com"),
    Err(PublicSuffixError::InvalidLabel(String::new()))
);
assert_eq!(
    Domain::parse("-bad.com"),
    Err(PublicSuffixError::InvalidLabel("-bad".to_string()))
);
assert_eq!(
    Domain::parse("a_b.com"),
    Err(PublicSuffixError::InvalidCharacters)
);
assert!(matches!(
    Domain::parse(&format!("{}.com", "a".repeat(64))),
    Err(PublicSuffixError::LabelTooLong)
));
assert!(matches!(
    Domain::parse(&"a".repeat(254)),
    Err(PublicSuffixError::DomainTooLong)
));
```

Validation rejects empty input, whitespace or control characters, IDNA
conversion failures, names longer than 253 bytes, and labels that are empty,
longer than 63 bytes, start or end with a hyphen, or use characters outside
`a-z`, `0-9` and `-`.

- `Domain#domain` raises for a host that is itself a public suffix; here
  `Domain::domain()` returns `Option<&str>` (`None`) and `parse` accepts it.
- `tld`, `sld`, `trd` and `domain` return `&str` slices of the normalized
  name; the input is stored in normalized ASCII form rather than keeping a
  separate Unicode copy.
- The list is a compile-time snapshot. There is no runtime list download or
  custom-list API in 0.1.0.

## Limits

- No runtime list updates or pluggable lists (fixed snapshot).
- Host names only: IP literals, ports, paths, URLs and email addresses must be
  split by the caller before calling `parse`. Invalid characters are rejected.
- No `Domain#canonical` / Unicode output helpers; `name()` is the punycode
  form.

## Data attribution

`data/public_suffix_list.dat` is the Public Suffix List from
<https://publicsuffix.org/list/public_suffix_list.dat>, licensed under the
Mozilla Public License 2.0 (<https://mozilla.org/MPL/2.0/>).

## Tests

```sh
cargo test -p public-suffix --all-features --locked --offline
```

The suite covers simple and deep domains, public-suffix hosts, wildcard and
exception rules (`*.ck`, `www.ck`, `*.kawasaki.jp`), PRIVATE-section rules,
the implicit `*` fallback, normalization and trailing dots, IDN and punycode
rules, exact 63-byte label and 253-byte domain limits, invalid labels,
characters and controls, hashing/equality and error display messages.

## License

MIT (crate code). The vendored Public Suffix List data is MPL 2.0.

[port-repo]: https://github.com/Bindles/public-suffix
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/public-suffix
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/public-suffix-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
