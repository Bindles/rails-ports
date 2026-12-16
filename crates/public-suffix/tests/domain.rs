use public_suffix::{public_suffix_of, Domain, PublicSuffixError};

fn parsed(input: &str) -> Domain {
    Domain::parse(input).expect("valid host")
}

#[test]
fn simple_domain() {
    let d = parsed("www.example.com");
    assert_eq!(d.name(), "www.example.com");
    assert_eq!(d.tld(), "com");
    assert_eq!(d.sld(), "example");
    assert_eq!(d.trd(), "www");
    assert_eq!(d.subdomain(), "www");
    assert_eq!(d.domain(), Some("example.com"));
    assert!(!d.is_public_suffix());
}

#[test]
fn deep_subdomain_of_two_label_suffix() {
    let d = parsed("a.b.example.co.uk");
    assert_eq!(d.tld(), "co.uk");
    assert_eq!(d.sld(), "example");
    assert_eq!(d.trd(), "a.b");
    assert_eq!(d.subdomain(), "a.b");
    assert_eq!(d.domain(), Some("example.co.uk"));
    assert!(!d.is_public_suffix());
}

#[test]
fn registrable_domain_has_empty_trd() {
    let d = parsed("example.com");
    assert_eq!(d.tld(), "com");
    assert_eq!(d.sld(), "example");
    assert_eq!(d.trd(), "");
    assert_eq!(d.subdomain(), "");
    assert_eq!(d.domain(), Some("example.com"));
    assert!(!d.is_public_suffix());
}

#[test]
fn host_that_is_a_public_suffix() {
    let com = parsed("com");
    assert_eq!(com.name(), "com");
    assert_eq!(com.tld(), "com");
    assert_eq!(com.sld(), "");
    assert_eq!(com.trd(), "");
    assert_eq!(com.subdomain(), "");
    assert_eq!(com.domain(), None);
    assert!(com.is_public_suffix());

    let co_uk = parsed("co.uk");
    assert_eq!(co_uk.name(), "co.uk");
    assert_eq!(co_uk.tld(), "co.uk");
    assert_eq!(co_uk.sld(), "");
    assert_eq!(co_uk.trd(), "");
    assert_eq!(co_uk.domain(), None);
    assert!(co_uk.is_public_suffix());
}

#[test]
fn wildcard_rule_makes_both_label_and_suffix_public() {
    // PSL: *.ck
    let foo = parsed("foo.ck");
    assert_eq!(foo.tld(), "foo.ck");
    assert_eq!(foo.sld(), "");
    assert_eq!(foo.trd(), "");
    assert_eq!(foo.domain(), None);
    assert!(foo.is_public_suffix());

    // A subdomain under foo.ck gets foo.ck as its public suffix.
    let a = parsed("a.foo.ck");
    assert_eq!(a.tld(), "foo.ck");
    assert_eq!(a.sld(), "a");
    assert_eq!(a.trd(), "");
    assert_eq!(a.domain(), Some("a.foo.ck"));
    assert!(!a.is_public_suffix());

    let deep = parsed("a.b.foo.ck");
    assert_eq!(deep.tld(), "foo.ck");
    assert_eq!(deep.sld(), "b");
    assert_eq!(deep.trd(), "a");
    assert_eq!(deep.domain(), Some("b.foo.ck"));
    assert_eq!(deep.subdomain(), "a");
}

#[test]
fn exception_rule_removes_leftmost_rule_label() {
    // PSL has both *.ck and !www.ck.
    let www = parsed("www.ck");
    assert_eq!(www.name(), "www.ck");
    assert_eq!(www.tld(), "ck");
    assert_eq!(www.sld(), "www");
    assert_eq!(www.trd(), "");
    assert_eq!(www.domain(), Some("www.ck"));
    assert!(!www.is_public_suffix());

    let sub = parsed("sub.www.ck");
    assert_eq!(sub.tld(), "ck");
    assert_eq!(sub.sld(), "www");
    assert_eq!(sub.trd(), "sub");
    assert_eq!(sub.domain(), Some("www.ck"));
    assert_eq!(sub.subdomain(), "sub");

    let deep = parsed("a.b.www.ck");
    assert_eq!(deep.tld(), "ck");
    assert_eq!(deep.sld(), "www");
    assert_eq!(deep.trd(), "a.b");
    assert_eq!(deep.domain(), Some("www.ck"));
}

#[test]
fn kawasaki_jp_wildcard_and_exception() {
    // PSL: *.kawasaki.jp and !city.kawasaki.jp.
    let city = parsed("city.kawasaki.jp");
    assert_eq!(city.tld(), "kawasaki.jp");
    assert_eq!(city.sld(), "city");
    assert_eq!(city.trd(), "");
    assert_eq!(city.domain(), Some("city.kawasaki.jp"));
    assert!(!city.is_public_suffix());

    let sub_city = parsed("www.city.kawasaki.jp");
    assert_eq!(sub_city.tld(), "kawasaki.jp");
    assert_eq!(sub_city.sld(), "city");
    assert_eq!(sub_city.trd(), "www");
    assert_eq!(sub_city.domain(), Some("city.kawasaki.jp"));

    // Any other label becomes part of the public suffix via *.kawasaki.jp.
    let other = parsed("foo.kawasaki.jp");
    assert_eq!(other.tld(), "foo.kawasaki.jp");
    assert_eq!(other.domain(), None);
    assert!(other.is_public_suffix());

    let under_other = parsed("sub.foo.kawasaki.jp");
    assert_eq!(under_other.tld(), "foo.kawasaki.jp");
    assert_eq!(under_other.sld(), "sub");
    assert_eq!(under_other.domain(), Some("sub.foo.kawasaki.jp"));
}

#[test]
fn private_section_rules_are_used() {
    // PSL PRIVATE section: blogspot.com.
    let blog = parsed("foo.blogspot.com");
    assert_eq!(blog.tld(), "blogspot.com");
    assert_eq!(blog.sld(), "foo");
    assert_eq!(blog.trd(), "");
    assert_eq!(blog.domain(), Some("foo.blogspot.com"));
    assert!(!blog.is_public_suffix());

    let blogspot = parsed("blogspot.com");
    assert_eq!(blogspot.tld(), "blogspot.com");
    assert_eq!(blogspot.domain(), None);
    assert!(blogspot.is_public_suffix());

    let deep = parsed("a.b.blogspot.com");
    assert_eq!(deep.tld(), "blogspot.com");
    assert_eq!(deep.sld(), "b");
    assert_eq!(deep.trd(), "a");
    assert_eq!(deep.domain(), Some("b.blogspot.com"));
}

#[test]
fn unknown_tld_uses_implicit_star_rule() {
    let d = parsed("a.b.unknown");
    assert_eq!(d.tld(), "unknown");
    assert_eq!(d.sld(), "b");
    assert_eq!(d.trd(), "a");
    assert_eq!(d.domain(), Some("b.unknown"));
    assert_eq!(d.subdomain(), "a");

    // Single-label hosts are valid: they are public suffixes via the implicit *.
    let local = parsed("localhost");
    assert_eq!(local.tld(), "localhost");
    assert_eq!(local.sld(), "");
    assert_eq!(local.domain(), None);
    assert!(local.is_public_suffix());

    // A single-label unknown TLD behaves the same under a real TLD.
    let tld = parsed("a.unknown");
    assert_eq!(tld.tld(), "unknown");
    assert_eq!(tld.sld(), "a");
    assert_eq!(tld.domain(), Some("a.unknown"));
}

#[test]
fn normalization_lowercase_trim_and_trailing_dot() {
    let upper = parsed("WWW.Example.COM");
    assert_eq!(upper.name(), "www.example.com");
    assert_eq!(upper.tld(), "com");
    assert_eq!(upper.domain(), Some("example.com"));

    let dot = parsed("www.example.com.");
    assert_eq!(dot, upper);

    let padded = parsed("  www.example.com\t");
    assert_eq!(padded, upper);

    assert_eq!(upper.to_string(), "www.example.com");
}

#[test]
fn from_str_and_display() {
    let d: Domain = "www.example.co.uk".parse().unwrap();
    assert_eq!(d.domain(), Some("example.co.uk"));
    assert_eq!(format!("{d}"), "www.example.co.uk");
    assert!("not a host".parse::<Domain>().is_err());
}

#[test]
fn idn_hosts_and_unicode_rules() {
    // 公司.cn is a Unicode rule in the PSL; 食狮 is a classic IDN label.
    let d = parsed("www.食狮.公司.cn");
    assert_eq!(d.name(), "www.xn--85x722f.xn--55qx5d.cn");
    assert_eq!(d.tld(), "xn--55qx5d.cn");
    assert_eq!(d.sld(), "xn--85x722f");
    assert_eq!(d.trd(), "www");
    assert_eq!(d.domain(), Some("xn--85x722f.xn--55qx5d.cn"));

    let dotted = parsed("www.食狮.公司.cn.");
    assert_eq!(dotted, d);

    // 中国 is an ICANN rule; the Unicode host normalizes to punycode.
    let china = parsed("www.食狮.中国");
    assert_eq!(china.name(), "www.xn--85x722f.xn--fiqs8s");
    assert_eq!(china.tld(), "xn--fiqs8s");
    assert_eq!(china.sld(), "xn--85x722f");
    assert_eq!(china.trd(), "www");
    assert_eq!(china.domain(), Some("xn--85x722f.xn--fiqs8s"));

    // Unicode rule aéroport.ci and the Unicode host it covers normalize alike.
    let airport = parsed("www.aéroport.ci");
    let airport_ascii = parsed("www.xn--aroport-bya.ci");
    assert_eq!(airport, airport_ascii);
    assert_eq!(airport.tld(), "xn--aroport-bya.ci");
    assert_eq!(airport.sld(), "www");
    assert_eq!(airport.domain(), Some("www.xn--aroport-bya.ci"));
}

#[test]
fn public_suffix_of_helper() {
    assert_eq!(public_suffix_of("www.example.co.uk").unwrap(), "co.uk");
    assert_eq!(public_suffix_of("a.b.unknown").unwrap(), "unknown");
    assert_eq!(public_suffix_of("www.ck").unwrap(), "ck");
    assert_eq!(public_suffix_of("foo.ck").unwrap(), "foo.ck");
    assert_eq!(
        public_suffix_of("a..b").unwrap_err(),
        PublicSuffixError::InvalidLabel(String::new())
    );
}

#[test]
fn empty_and_dot_only_inputs() {
    assert_eq!(Domain::parse(""), Err(PublicSuffixError::Empty));
    assert_eq!(Domain::parse("   "), Err(PublicSuffixError::Empty));
    assert_eq!(Domain::parse("."), Err(PublicSuffixError::Empty));
    assert_eq!(
        Domain::parse(".."),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
}

#[test]
fn invalid_labels() {
    assert_eq!(
        Domain::parse("a..b"),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
    assert_eq!(
        Domain::parse(".example.com"),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
    assert_eq!(
        Domain::parse("example.com.."),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
    assert!(matches!(
        Domain::parse("-a.com"),
        Err(PublicSuffixError::InvalidLabel(_))
    ));
    assert!(matches!(
        Domain::parse("a-.com"),
        Err(PublicSuffixError::InvalidLabel(_))
    ));
    assert!(matches!(
        Domain::parse("a.-b.com"),
        Err(PublicSuffixError::InvalidLabel(_))
    ));

    let long_label = format!("{}.com", "a".repeat(64));
    assert_eq!(
        Domain::parse(&long_label),
        Err(PublicSuffixError::LabelTooLong)
    );

    let max_label = format!("{}.com", "a".repeat(63));
    assert!(Domain::parse(&max_label).is_ok());
}

#[test]
fn invalid_characters_and_whitespace() {
    assert_eq!(
        Domain::parse("bad domain.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert_eq!(
        Domain::parse("exa_mple.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert_eq!(
        Domain::parse("a@b.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert_eq!(
        Domain::parse("example.com/path"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert_eq!(
        Domain::parse("a*b.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert!(Domain::parse("a\nb.com").is_err());
    assert!(Domain::parse("a\tb.com").is_err());
}

#[test]
fn domain_too_long() {
    // 4 labels of 63 chars plus 3 dots = 255 bytes, over the 253 limit.
    let label = "a".repeat(63);
    let host = format!("{label}.{label}.{label}.{label}");
    assert_eq!(domain_len(&host), 255);
    assert_eq!(Domain::parse(&host), Err(PublicSuffixError::DomainTooLong));

    // 253 bytes is the allowed maximum: 63 + 1 + 63 + 1 + 63 + 1 + 61 = 253.
    let last = "b".repeat(61);
    let max_host = format!("{label}.{label}.{label}.{last}");
    assert_eq!(domain_len(&max_host), 253);
    let d = Domain::parse(&max_host).unwrap();
    assert_eq!(d.tld(), last);
    assert_eq!(d.name(), max_host);
}

fn domain_len(host: &str) -> usize {
    host.len()
}

#[test]
fn label_boundaries_and_hyphen_rules() {
    let label63 = "a".repeat(63);
    let host = format!("{label63}.com");
    let d = parsed(&host);
    assert_eq!(d.tld(), "com");
    assert_eq!(d.sld(), label63);
    assert_eq!(d.domain(), Some(host.as_str()));
    assert_eq!(d.trd(), "");

    let label64 = "b".repeat(64);
    assert_eq!(
        Domain::parse(&format!("{label64}.com")),
        Err(PublicSuffixError::LabelTooLong)
    );
    assert_eq!(
        Domain::parse("-bad.com"),
        Err(PublicSuffixError::InvalidLabel("-bad".to_string()))
    );
    assert_eq!(
        Domain::parse("bad-.com"),
        Err(PublicSuffixError::InvalidLabel("bad-".to_string()))
    );
    assert_eq!(
        Domain::parse(".example.com"),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
    assert_eq!(
        Domain::parse("a..example.com"),
        Err(PublicSuffixError::InvalidLabel(String::new()))
    );
    assert_eq!(
        Domain::parse("a_b.example.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
    assert_eq!(
        Domain::parse("a\u{0000}b.example.com"),
        Err(PublicSuffixError::InvalidCharacters)
    );
}

#[test]
fn equality_hashing_and_error_display() {
    let first = parsed("WWW.Example.COM.");
    let second = parsed("www.example.com");
    assert_eq!(first, second);
    let mut set = std::collections::HashSet::new();
    assert!(set.insert(first.clone()));
    assert!(!set.insert(second));
    assert_eq!(first.to_string(), "www.example.com");

    assert_eq!(PublicSuffixError::Empty.to_string(), "domain is empty");
    assert_eq!(
        PublicSuffixError::LabelTooLong.to_string(),
        "domain label is longer than 63 bytes"
    );
    assert_eq!(
        PublicSuffixError::DomainTooLong.to_string(),
        "domain is longer than 253 bytes"
    );
    assert_eq!(
        PublicSuffixError::InvalidCharacters.to_string(),
        "invalid character in domain"
    );
    assert_eq!(
        PublicSuffixError::InvalidLabel("bad".to_string()).to_string(),
        "invalid domain label: \"bad\""
    );
    assert_eq!(
        PublicSuffixError::Idna("bad".to_string()).to_string(),
        "invalid internationalized domain name: bad"
    );
}
