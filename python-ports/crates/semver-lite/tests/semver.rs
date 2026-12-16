use semver_lite::{Identifier, SemverError, Version};

fn v(input: &str) -> Version {
    Version::parse(input).unwrap()
}

#[test]
fn parses_and_displays_full_versions() {
    let version = Version::parse("1.2.3-alpha.1+build.5.x").unwrap();
    assert_eq!(version.major, 1);
    assert_eq!(version.minor, 2);
    assert_eq!(version.patch, 3);
    assert_eq!(
        version.pre,
        vec![Identifier::Alpha("alpha".into()), Identifier::Numeric(1)]
    );
    assert_eq!(version.build, vec!["build", "5", "x"]);
    assert_eq!(version.to_string(), "1.2.3-alpha.1+build.5.x");
    assert!(version.is_prerelease());
    assert!(!v("1.2.3").is_prerelease());
    assert_eq!(v("0.0.0").to_string(), "0.0.0");
    assert_eq!("2.0.0-0".parse::<Version>().unwrap().to_string(), "2.0.0-0");
}

#[test]
fn build_identifiers_allow_leading_zeros_and_hyphens() {
    let version = v("1.0.0-rc-1.0a.0+001.sha-abc.2026");
    assert_eq!(version.to_string(), "1.0.0-rc-1.0a.0+001.sha-abc.2026");
    assert_eq!(version.pre[0], Identifier::Alpha("rc-1".into()));
    assert_eq!(version.pre[1], Identifier::Alpha("0a".into()));
    assert_eq!(version.pre[2], Identifier::Numeric(0));
    assert_eq!(version.build, vec!["001", "sha-abc", "2026"]);
}

#[test]
fn precedence_chain_matches_semver_spec() {
    let chain = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
    ];
    for pair in chain.windows(2) {
        let left = v(pair[0]);
        let right = v(pair[1]);
        assert!(left < right, "expected {} < {}", pair[0], pair[1]);
        assert!(right > left);
    }
    assert!(v("1.0.0-1") < v("1.0.0-alpha"));
    assert!(v("1.0.0-alpha.1") < v("1.0.0-alpha.2"));
    assert!(v("1.0.0-alpha.1") < v("1.0.0-alpha.1.1"));
    assert!(v("1.2.0") > v("1.1.99"));
    assert!(v("2.0.0") > v("1.999.999"));
}

#[test]
fn build_metadata_is_ignored_for_equality_and_ordering() {
    let a = v("1.0.0+build.1");
    let b = v("1.0.0+build.2");
    assert_eq!(a, b);
    assert_eq!(a.cmp(&b), std::cmp::Ordering::Equal);
    assert!(!a.exact_eq(&b));
    assert!(a.exact_eq(&v("1.0.0+build.1")));
    assert!(!(v("1.0.0-alpha+a") < v("1.0.0-alpha+b")));
    assert_eq!(v("1.0.0-alpha+a"), v("1.0.0-alpha+b"));
}

#[test]
fn invalid_versions_are_rejected() {
    assert_eq!(Version::parse(""), Err(SemverError::Empty));
    assert_eq!(Version::parse("   "), Err(SemverError::Whitespace));
    assert_eq!(Version::parse(" 1.2.3"), Err(SemverError::Whitespace));
    assert_eq!(Version::parse("1.2.3 "), Err(SemverError::Whitespace));
    assert_eq!(Version::parse("1.2"), Err(SemverError::CoreParts));
    assert_eq!(Version::parse("1.2.3.4"), Err(SemverError::CoreParts));
    assert_eq!(
        Version::parse("v1.2.3"),
        Err(SemverError::InvalidNumber("v1".into()))
    );
    assert_eq!(
        Version::parse("1.2.x"),
        Err(SemverError::InvalidNumber("x".into()))
    );
    assert_eq!(
        Version::parse("01.2.3"),
        Err(SemverError::LeadingZero("01".into()))
    );
    assert_eq!(
        Version::parse("1.02.3"),
        Err(SemverError::LeadingZero("02".into()))
    );
    assert_eq!(
        Version::parse("1.2.03"),
        Err(SemverError::LeadingZero("03".into()))
    );
    assert_eq!(Version::parse("1.2.3-"), Err(SemverError::EmptySuffix));
    assert_eq!(Version::parse("1.2.3+"), Err(SemverError::EmptySuffix));
    assert_eq!(
        Version::parse("1.2.3-01"),
        Err(SemverError::LeadingZero("01".into()))
    );
    assert_eq!(
        Version::parse("1.2.3-a..b"),
        Err(SemverError::EmptyIdentifier)
    );
    assert_eq!(
        Version::parse("1.2.3+a..b"),
        Err(SemverError::EmptyIdentifier)
    );
    assert_eq!(
        Version::parse("1.2.3-a_b"),
        Err(SemverError::InvalidIdentifier("a_b".into()))
    );
    assert_eq!(
        Version::parse("1.2.3+a b"),
        Err(SemverError::InvalidIdentifier("a b".into()))
    );
    assert_eq!(
        Version::parse("1.2.3+a+b"),
        Err(SemverError::InvalidIdentifier("a+b".into()))
    );
    assert_eq!(
        Version::parse("18446744073709551616.0.0"),
        Err(SemverError::NumericOverflow("18446744073709551616".into()))
    );
    assert_eq!(
        Version::parse("1.0.0-18446744073709551616"),
        Err(SemverError::NumericOverflow("18446744073709551616".into()))
    );
    assert!(format!("{}", SemverError::Empty).contains("empty"));
}

#[test]
fn bumps_reset_lower_parts_and_suffixes() {
    let version = v("1.2.3-rc.1+build.9");
    assert_eq!(version.bump_patch().to_string(), "1.2.4");
    assert_eq!(version.bump_minor().to_string(), "1.3.0");
    assert_eq!(version.bump_major().to_string(), "2.0.0");
    assert_eq!(
        Version::new(u64::MAX, 5, 5).bump_major().to_string(),
        format!("{}.0.0", u64::MAX)
    );
    assert_eq!(
        Version::new(1, 2, u64::MAX).bump_patch(),
        Version::new(1, 2, u64::MAX)
    );
}

#[test]
fn exact_eq_and_error_display_cover_all_fields_and_variants() {
    fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}
    assert_error::<SemverError>();

    let release = v("1.2.3");
    let rc = v("1.2.3-rc.1");
    assert!(!release.exact_eq(&rc));
    assert!(!rc.exact_eq(&release));
    assert_ne!(release, rc);
    assert!(v("1.2.3").exact_eq(&release));

    // Alphanumeric prerelease identifiers may start with digits or zeros;
    // only all-numeric identifiers reject leading zeros.
    let alpha = v("1.2.3-01a.0a.0-1+001");
    assert_eq!(
        alpha.pre,
        vec![
            Identifier::Alpha("01a".into()),
            Identifier::Alpha("0a".into()),
            Identifier::Alpha("0-1".into()),
        ]
    );
    assert_eq!(alpha.build, vec!["001"]);
    assert_eq!(alpha.to_string(), "1.2.3-01a.0a.0-1+001");

    for error in [
        SemverError::Empty,
        SemverError::Whitespace,
        SemverError::CoreParts,
        SemverError::InvalidNumber("x".into()),
        SemverError::LeadingZero("01".into()),
        SemverError::NumericOverflow("18446744073709551616".into()),
        SemverError::EmptySuffix,
        SemverError::EmptyIdentifier,
        SemverError::InvalidIdentifier("a_b".into()),
    ] {
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn from_str_works_with_collection() {
    let versions: Vec<Version> = ["1.0.0", "1.0.0-rc.1", "0.9.0"]
        .iter()
        .map(|text| text.parse().unwrap())
        .collect();
    let mut sorted = versions.clone();
    sorted.sort();
    assert_eq!(sorted[0], v("0.9.0"));
    assert_eq!(sorted[1], v("1.0.0-rc.1"));
    assert_eq!(sorted[2], v("1.0.0"));
}

#[test]
fn new_and_maximum_values_parse_and_bump() {
    let version = Version::new(1, 2, 3);
    assert_eq!(version.to_string(), "1.2.3");
    assert!(version.pre.is_empty());
    assert!(version.build.is_empty());
    assert!(!version.is_prerelease());
    assert_eq!(version, v("1.2.3"));
    assert_eq!(version.bump_patch(), Version::new(1, 2, 4));
    assert_eq!(version.bump_minor(), Version::new(1, 3, 0));
    assert_eq!(version.bump_major(), Version::new(2, 0, 0));

    let max = format!("{}.{}.{}", u64::MAX, u64::MAX, u64::MAX);
    let parsed = v(&max);
    assert_eq!(parsed.major, u64::MAX);
    assert_eq!(parsed.minor, u64::MAX);
    assert_eq!(parsed.patch, u64::MAX);
    assert_eq!(parsed.to_string(), max);
    assert_eq!(parsed.bump_patch(), parsed);

    let max_pre = v(&format!("1.0.0-{}", u64::MAX));
    assert_eq!(max_pre.pre, vec![Identifier::Numeric(u64::MAX)]);
}

#[test]
fn prerelease_ascii_order_and_exact_equality_fields() {
    assert!(v("1.0.0-A") < v("1.0.0-a"));
    assert!(v("1.0.0-B") < v("1.0.0-a"));
    assert!(v("1.0.0-0") < v("1.0.0-A"));
    assert!(v("1.0.0-a") < v("1.0.0-a.0"));

    let alpha = v("1.0.0-rc.1+one");
    let beta = v("1.0.0-rc.1+two");
    assert_eq!(alpha, beta);
    assert!(!alpha.exact_eq(&beta));
    assert!(alpha.exact_eq(&v("1.0.0-rc.1+one")));
    assert!(!alpha.exact_eq(&v("1.0.0-rc.2+one")));
    assert_eq!(alpha.build, vec!["one"]);
    assert_eq!(beta.build, vec!["two"]);
}
