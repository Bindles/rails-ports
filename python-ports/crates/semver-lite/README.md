# semver-lite

Semantic Versioning 2.0.0 parsing, display and precedence comparison for Rust, shaped like Python's [`semver`](https://github.com/python-semver/python-semver) package. Parse strict versions, carry prerelease and build identifiers, sort by SemVer precedence, and bump major, minor or patch parts.

**Ports:** `semver` (PyPI: `semver`).

Part of `python-ports` (#rustports) (0.1.0).

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

```toml
[dependencies]
semver-lite = { path = "../python-ports/crates/semver-lite" }
```

Dependencies: none.

## Quick start

```rust
use semver_lite::{Identifier, Version};

let alpha: Version = "1.2.3-alpha.1+build.5".parse().unwrap();
let release: Version = "1.2.3".parse().unwrap();

assert_eq!(alpha.major, 1);
assert_eq!(alpha.pre[0], Identifier::Alpha("alpha".into()));
assert_eq!(alpha.pre[1], Identifier::Numeric(1));
assert_eq!(alpha.build, vec!["build", "5"]);

assert!(alpha < release);
assert_eq!(alpha.to_string(), "1.2.3-alpha.1+build.5");
assert_eq!(release.bump_minor().to_string(), "1.3.0");

// Build metadata is ignored for precedence.
let a: Version = "1.0.0+one".parse().unwrap();
let b: Version = "1.0.0+two".parse().unwrap();
assert_eq!(a, b);
assert!(!a.exact_eq(&b));
```

## API

| Item | Behaviour |
|---|---|
| `Version::parse(&str)`, `"…".parse::<Version>()` | Strict SemVer 2.0.0 parse with `SemverError`. |
| `Version::new(major, minor, patch)` | Build a release version with no suffixes. |
| `major`, `minor`, `patch` | Public `u64` numeric fields. |
| `pre` | Public `Vec<Identifier>` (`Identifier::Numeric(u64)` or `Identifier::Alpha(String)`). |
| `build` | Public `Vec<String>` build identifiers. |
| `is_prerelease()` | True when `pre` is not empty. |
| `precedence_cmp(&other)` | SemVer precedence comparison. |
| `exact_eq(&other)` | Compare core, prerelease and build metadata exactly. |
| `bump_major()`, `bump_minor()`, `bump_patch()` | Reset lower parts and suffixes; saturating at `u64::MAX`. |
| `Display`, `FromStr`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` | Round-trip formatting, parsing and precedence ordering. |
| `SemverError` | Typed parse errors with `Display` and `std::error::Error`. |

## Behaviour notes

- **Strict grammar.** Three dot-separated numeric core parts, optional `-` prerelease and optional `+` build metadata. Leading `v`, leading/trailing whitespace, missing parts, extra core parts and empty dot-separated identifiers are rejected.
- **Leading zeros.** Core numbers and purely numeric prerelease identifiers reject leading zeros (`01` is an error; `0` is valid). Alphanumeric prerelease identifiers may start with digits or zeros (`1.2.3-01a` is valid as an alpha identifier); only all-numeric identifiers reject leading zeros. Build identifiers may have leading zeros (`001` is valid, as SemVer 2.0.0 allows).
- **Precedence.** Major, then minor, then patch are compared numerically. A prerelease has lower precedence than the same release. Prerelease identifiers are compared left to right: numeric identifiers compare numerically and rank lower than alphanumeric identifiers; alphanumeric identifiers compare in ASCII order; a shorter list ranks lower when all shared identifiers match. This matches the SemVer 2.0.0 example chain: `1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0-rc.1 < 1.0.0`.
- **Build metadata is ignored by precedence.** `1.0.0+a` and `1.0.0+b` compare equal with `==` and `Ord`, while `to_string()` and `build` keep the original identifiers. Use `exact_eq` when build metadata must match.
- **Round-trip display.** `Version::parse(text)?.to_string()` reproduces the canonical version text, including numeric, alpha and hyphenated identifiers.
- **Bumps clear suffixes.** `bump_patch` keeps major/minor and clears prerelease/build; `bump_minor` resets patch; `bump_major` resets minor and patch. Saturation at `u64::MAX` avoids overflow panics.
- **Parsing and formatting cost.** Core parts are split without a temporary vector, identifier lists reserve capacity, and number parsing uses checked decimal accumulation. Display writes build identifiers directly into the formatter without joining a temporary string.

## Divergences and limits

- Strict SemVer 2.0.0 only. Python-semver's optional `v` prefix, loose parsing, `VersionInfo` tuple helpers, `match`, `compare`, wildcard constraints and `SemVerDict` / `SemVerRange` APIs are not ported.
- Numeric core parts and numeric prerelease identifiers must fit in `u64`. Longer numeric identifiers are rejected with `NumericOverflow`, even though SemVer 2.0.0 allows arbitrary-length numeric identifiers.
- Build metadata is stored as raw strings without numeric parsing or overflow limits. There is no `Hash` implementation because equality ignores build metadata.
- No version-requirement specifier matching (`^1.2`, `~1.2`, ranges) and no dependency resolution.
- Saturation on bump differs from Python integers, which grow without bound.

## Tests

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
cargo test -p semver-lite --all-features --locked --offline
```

The suite covers full parsing and display, `Version::new` and maximum `u64` values, leading zeros in build metadata, alphanumeric identifiers that start with digits, ASCII and numeric prerelease ordering, the SemVer precedence chain, build metadata and prerelease equality rules (`exact_eq`), every parse error class and its `Display` output, bumps and saturation, `FromStr` and sorting.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/semver-lite
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/semver-lite
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/semver-lite-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
