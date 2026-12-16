use useragent::{Parser, Rule};

#[test]
fn parses_chrome_on_windows() {
    let ua = Parser::new().parse(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
    );
    assert_eq!(ua.browser, "Chrome");
    assert_eq!(ua.browser_version.as_deref(), Some("120.0.0.0"));
    assert_eq!(ua.os, "Windows");
    assert_eq!(ua.os_version.as_deref(), Some("10.0"));
    assert_eq!(ua.device, "Desktop");
    assert!(!ua.bot);
}

#[test]
fn parses_edge_safari_and_iphone() {
    let edge = Parser::new().parse(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 Edg/120.0.2210.61",
    );
    assert_eq!(edge.browser, "Edge");
    assert_eq!(edge.browser_version.as_deref(), Some("120.0.2210.61"));
    let safari = Parser::new().parse(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.2 Mobile/15E148 Safari/604.1",
    );
    assert_eq!(safari.browser, "Safari");
    assert_eq!(safari.browser_version.as_deref(), Some("17.2"));
    assert_eq!(safari.os, "iOS");
    assert_eq!(safari.os_version.as_deref(), Some("17.2"));
    assert_eq!(safari.device, "iPhone");
}

#[test]
fn parses_firefox_and_android() {
    let firefox = Parser::new()
        .parse("Mozilla/5.0 (X11; Linux x86_64; rv:121.0) Gecko/20100101 Firefox/121.0");
    assert_eq!(firefox.browser, "Firefox");
    assert_eq!(firefox.browser_version.as_deref(), Some("121.0"));
    assert_eq!(firefox.os, "Linux");
    assert_eq!(firefox.device, "Desktop");
    let android = Parser::new().parse(
        "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36",
    );
    assert_eq!(android.browser, "Chrome");
    assert_eq!(android.os, "Android");
    assert_eq!(android.os_version.as_deref(), Some("14"));
    assert_eq!(android.device, "Android");
}

#[test]
fn detects_bots_unknowns_and_custom_rules() {
    let bot = Parser::new()
        .parse("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)");
    assert!(bot.bot);
    assert_eq!(bot.browser, "Bot");
    assert_eq!(bot.browser_version, None);
    assert_eq!(bot.device, "Bot");
    let other = Parser::new().parse("hello");
    assert_eq!(other.browser, "Other");
    assert_eq!(other.os, "Other");
    assert_eq!(other.device, "Other");
    let custom = Parser::new()
        .with_rule(Rule::new("MyApp/", "MyApp").os("Plan9").device("Phone"))
        .parse("MyApp/2.5 (Plan9)");
    assert_eq!(custom.browser, "MyApp");
    assert_eq!(custom.browser_version.as_deref(), Some("2.5"));
    assert_eq!(custom.os, "Plan9");
    assert_eq!(custom.device, "Phone");
}
