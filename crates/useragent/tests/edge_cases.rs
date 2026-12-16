use useragent::{Parser, Rule};

#[test]
fn parses_ipad_macos_windows_without_version_and_unknown_os() {
    let parser = Parser::new();
    let ipad = parser.parse(
        "Mozilla/5.0 (iPad; CPU OS 17_4 like Mac OS X) AppleWebKit/605.1.15 Version/17.4 Mobile/15E148 Safari/604.1",
    );
    assert_eq!(ipad.browser, "Safari");
    assert_eq!(ipad.browser_version.as_deref(), Some("17.4"));
    assert_eq!(ipad.os, "iOS");
    assert_eq!(ipad.os_version.as_deref(), Some("17.4"));
    assert_eq!(ipad.device, "iPad");
    assert!(!ipad.bot);

    let mac = parser.parse(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17.1 Safari/605.1.15",
    );
    assert_eq!(mac.browser, "Safari");
    assert_eq!(mac.browser_version.as_deref(), Some("17.1"));
    assert_eq!(mac.os, "macOS");
    assert_eq!(mac.os_version.as_deref(), Some("10.15.7"));
    assert_eq!(mac.device, "Desktop");

    let windows = parser.parse("Windows Chrome/100");
    assert_eq!(windows.browser, "Chrome");
    assert_eq!(windows.browser_version.as_deref(), Some("100"));
    assert_eq!(windows.os, "Windows");
    assert_eq!(windows.os_version, None);
    assert_eq!(windows.device, "Desktop");

    let android = parser.parse("Android Mobile Safari/537.36");
    assert_eq!(android.os, "Android");
    assert_eq!(android.os_version, None);
    assert_eq!(android.device, "Android");

    let postman = parser.parse("PostmanRuntime/7.32.3");
    assert_eq!(postman.browser, "PostmanRuntime");
    assert_eq!(postman.browser_version.as_deref(), Some("7.32.3"));
    assert_eq!(postman.os, "Other");
    assert_eq!(postman.device, "Other");
}

#[test]
fn parses_ios_chrome_opera_firefox_ios_and_curl() {
    let parser = Parser::new();
    let crios = parser.parse(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 16_5 like Mac OS X) AppleWebKit/605.1.15 CriOS/118.0 Mobile/15E148 Safari/604.1",
    );
    assert_eq!(crios.browser, "Chrome");
    assert_eq!(crios.browser_version.as_deref(), Some("118.0"));
    assert_eq!(crios.os, "iOS");
    assert_eq!(crios.os_version.as_deref(), Some("16.5"));
    assert_eq!(crios.device, "iPhone");

    let fxi = parser.parse(
        "Mozilla/5.0 (iPad; CPU OS 16_5 like Mac OS X) AppleWebKit/605.1.15 FxiOS/119.0 Mobile/15E148 Safari/604.1",
    );
    assert_eq!(fxi.browser, "Firefox");
    assert_eq!(fxi.browser_version.as_deref(), Some("119.0"));
    assert_eq!(fxi.os, "iOS");
    assert_eq!(fxi.os_version.as_deref(), Some("16.5"));
    assert_eq!(fxi.device, "iPad");

    let opera = parser.parse("Mozilla/5.0 (Windows NT 10.0) AppleWebKit OPR/105.0.4970.34");
    assert_eq!(opera.browser, "Opera");
    assert_eq!(opera.browser_version.as_deref(), Some("105.0.4970.34"));
    assert_eq!(opera.os, "Windows");
    assert_eq!(opera.os_version.as_deref(), Some("10.0"));
    assert_eq!(opera.device, "Desktop");

    let curl = parser.parse("curl/8.4.0");
    assert_eq!(curl.browser, "curl");
    assert_eq!(curl.browser_version.as_deref(), Some("8.4.0"));
    assert_eq!(curl.os, "Other");
    assert_eq!(curl.device, "Other");
}

#[test]
fn safari_uses_version_token_or_falls_back_to_safari_token() {
    let parser = Parser::new();
    let with_version = parser.parse(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/17.2 Safari/605.1.15",
    );
    assert_eq!(with_version.browser, "Safari");
    assert_eq!(with_version.browser_version.as_deref(), Some("17.2"));

    let without_version =
        parser.parse("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Safari/605.1.15");
    assert_eq!(without_version.browser, "Safari");
    assert_eq!(without_version.browser_version.as_deref(), Some("605.1.15"));
    assert_eq!(without_version.os_version.as_deref(), Some("10.15.7"));
}

#[test]
fn versions_trim_trailing_separators_and_reject_empty_versions() {
    let parser = Parser::new();
    assert_eq!(
        parser.parse("Chrome/120.").browser_version.as_deref(),
        Some("120")
    );
    assert_eq!(
        parser.parse("Chrome/120_0").browser_version.as_deref(),
        Some("120.0")
    );
    let dot_only = parser.parse("Chrome/.");
    assert_eq!(dot_only.browser, "Other");
    assert_eq!(dot_only.browser_version, None);
    let underscore_only = parser.parse("Chrome/_");
    assert_eq!(underscore_only.browser, "Other");
    assert_eq!(underscore_only.browser_version, None);
    assert_eq!(parser.parse("Chrome/").browser, "Other");
}

#[test]
fn bots_override_browser_rules_and_custom_rules() {
    let parser = Parser::new().with_rule(Rule::new("MyApp/", "MyApp").os("Plan9").device("Phone"));
    let bing = parser.parse("Mozilla/5.0 (compatible; bingbot/2.0)");
    assert!(bing.bot);
    assert_eq!(bing.browser, "Bot");
    assert_eq!(bing.browser_version, None);
    assert_eq!(bing.device, "Bot");

    let bot_with_app = parser.parse("Googlebot/2.1 MyApp/1.2");
    assert!(bot_with_app.bot);
    assert_eq!(bot_with_app.browser, "Bot");
    assert_eq!(bot_with_app.browser_version, None);
    assert_eq!(bot_with_app.os, "Other");
    assert_eq!(bot_with_app.device, "Bot");

    let crawler = parser.parse("MyCrawler/1.0");
    assert!(crawler.bot);
    assert_eq!(crawler.browser, "Bot");
    assert!(parser.parse("SomeBOT/1").bot);
    assert!(parser.parse("Feed SLURP reader").bot);
}

#[test]
fn custom_rules_run_in_call_order() {
    let parser = Parser::new()
        .with_rule(Rule::new("App/", "First"))
        .with_rule(Rule::new("App/", "Second"));
    let ua = parser.parse("App/1.0");
    assert_eq!(ua.browser, "First");
    assert_eq!(ua.browser_version.as_deref(), Some("1.0"));
}

#[test]
fn custom_rules_match_tokens_with_optional_versions() {
    let parser = Parser::new()
        .with_rule(Rule::new("MyApp", "MyApp"))
        .with_rule(Rule::new("Plain", "Plain"))
        .with_rule(Rule::new("", "Empty"));
    let with_slash = parser.parse("MyApp/2.5");
    assert_eq!(with_slash.browser, "MyApp");
    assert_eq!(with_slash.browser_version.as_deref(), Some("2.5"));

    let without_version = parser.parse("MyApp client");
    assert_eq!(without_version.browser, "MyApp");
    assert_eq!(without_version.browser_version, None);

    let plain = parser.parse("Plain client");
    assert_eq!(plain.browser, "Plain");
    assert_eq!(plain.browser_version, None);

    assert_eq!(parser.parse("anything").browser, "Other");
}

#[test]
fn custom_rule_overrides_os_and_device_and_safari_version() {
    let parser = Parser::new()
        .with_rule(Rule::new("MyApp/", "MyApp").os("Plan9").device("Phone"))
        .with_rule(Rule::new("MyBrowser/", "Safari"));
    let ua = parser.parse("Mozilla/5.0 (Windows NT 10.0) MyApp/2.1 Second/1.0");
    assert_eq!(ua.browser, "MyApp");
    assert_eq!(ua.browser_version.as_deref(), Some("2.1"));
    assert_eq!(ua.os, "Plan9");
    assert_eq!(ua.os_version.as_deref(), Some("10.0"));
    assert_eq!(ua.device, "Phone");

    let safari = parser.parse("MyBrowser/1.0 Version/9.5");
    assert_eq!(safari.browser, "Safari");
    assert_eq!(safari.browser_version.as_deref(), Some("9.5"));

    let safari_no_version = parser.parse("MyBrowser/1.0");
    assert_eq!(safari_no_version.browser, "Safari");
    assert_eq!(safari_no_version.browser_version.as_deref(), Some("1.0"));
}

#[test]
fn default_parser_matches_new_and_handles_empty_input() {
    let empty = Parser::default().parse("");
    assert_eq!(empty.browser, "Other");
    assert_eq!(empty.browser_version, None);
    assert_eq!(empty.os, "Other");
    assert_eq!(empty.os_version, None);
    assert_eq!(empty.device, "Other");
    assert!(!empty.bot);

    let chrome = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36";
    assert_eq!(Parser::default().parse(chrome), Parser::new().parse(chrome));
}

#[test]
fn os_detection_prefers_mobile_platforms_over_linux_and_mac_tokens() {
    let parser = Parser::new();
    let android = parser
        .parse("Mozilla/5.0 (Linux; Android 14; Pixel 8) Chrome/120.0.0.0 Mobile Safari/537.36");
    assert_eq!(android.os, "Android");
    assert_eq!(android.os_version.as_deref(), Some("14"));
    assert_eq!(android.device, "Android");

    let iphone = parser
        .parse("Mozilla/5.0 (iPhone; CPU iPhone OS 17_1 like Mac OS X) Version/17.1 Safari/604.1");
    assert_eq!(iphone.os, "iOS");
    assert_eq!(iphone.os_version.as_deref(), Some("17.1"));
    assert_eq!(iphone.device, "iPhone");

    let linux = parser.parse("Mozilla/5.0 (X11; Linux x86_64) Firefox/121.0");
    assert_eq!(linux.os, "Linux");
    assert_eq!(linux.os_version, None);
    assert_eq!(linux.device, "Desktop");
}

#[test]
fn rule_builders_set_optional_overrides() {
    let rule = Rule::new("Token/", "Browser").os("Plan9").device("Tablet");
    assert_eq!(rule.token, "Token/");
    assert_eq!(rule.browser, "Browser");
    assert_eq!(rule.os.as_deref(), Some("Plan9"));
    assert_eq!(rule.device.as_deref(), Some("Tablet"));
    let base = Rule::new("Token/", "Browser");
    assert_eq!(base.os, None);
    assert_eq!(base.device, None);
}
