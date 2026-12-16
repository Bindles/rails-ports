use lograge::{LogLevel, Lograge, RequestLog};

#[test]
fn level_boundaries_and_display_names() {
    let cases = [
        (0, LogLevel::Info, "info"),
        (199, LogLevel::Info, "info"),
        (399, LogLevel::Info, "info"),
        (400, LogLevel::Warn, "warn"),
        (499, LogLevel::Warn, "warn"),
        (500, LogLevel::Error, "error"),
        (599, LogLevel::Error, "error"),
        (600, LogLevel::Info, "info"),
        (999, LogLevel::Info, "info"),
    ];
    for (status, level, name) in cases {
        assert_eq!(Lograge::level_for(status), level);
        assert_eq!(level.as_str(), name);
        assert_eq!(level.to_string(), name);
    }
}

#[test]
fn optional_fields_are_omitted_when_absent() {
    let request = RequestLog::new("GET", "/x", 204, 0);
    let output = Lograge::new().format(&request);
    assert_eq!(output.level, LogLevel::Info);
    assert_eq!(output.line, "method=GET path=/x status=204 duration_ms=0");
    let with_empty_ip = RequestLog::new("GET", "/x", 200, 1).remote_ip("");
    assert_eq!(
        Lograge::new().format(&with_empty_ip).line,
        "method=GET path=/x status=200 duration_ms=1 remote_ip=\"\""
    );
}

#[test]
fn params_keep_order_duplicates_and_empty_values() {
    let request = RequestLog::new("GET", "/search", 200, 4)
        .param("tag", "a")
        .param("tag", "b")
        .param("page", "2")
        .param("empty", "");
    let output = Lograge::new().format(&request);
    assert_eq!(
        output.line,
        "method=GET path=/search status=200 duration_ms=4 params=\"tag=a tag=b page=2 empty=\""
    );
}

#[test]
fn param_filter_is_exact_and_case_sensitive() {
    let request = RequestLog::new("POST", "/login", 200, 3)
        .param("password", "secret")
        .param("Password", "visible")
        .param("note", "plain");
    let output = Lograge::new().filter_param("password").format(&request);
    assert!(output
        .line
        .contains("params=\"password=[FILTERED] Password=visible note=plain\""));
    assert!(!output.line.contains("secret"));
    assert!(output.line.contains("visible"));
    assert!(Lograge::new()
        .filter_param("missing")
        .format(&request)
        .line
        .contains("password=secret"));
}

#[test]
fn quoting_escapes_backslashes_quotes_and_equals() {
    let request = RequestLog::new("POST", "/x", 200, 1)
        .param("quote", "say \"hi\"")
        .param("slash", "a\\b")
        .param("eq", "a=b");
    let line = Lograge::new().format(&request).line;
    assert!(line.contains("params=\"quote=say \\\"hi\\\" slash=a\\\\b eq=a=b\""));
    let custom = Lograge::new()
        .include_base(false)
        .custom_field("eq", "a=b")
        .custom_field("slash", "a\\b")
        .format(&request);
    assert_eq!(custom.line, "eq=\"a=b\" slash=\"a\\\\b\"");
}

#[test]
fn quoting_escapes_control_characters_to_keep_one_line() {
    let request = RequestLog::new("GET", "a\rb\tc\u{0001}d", 200, 1);
    let output = Lograge::new().format(&request);
    assert_eq!(
        output.line,
        "method=GET path=\"a\\rb\\tc\\u0001d\" status=200 duration_ms=1"
    );
    assert!(!output.line.contains('\r'));
    assert!(!output.line.contains('\t'));
    assert!(!output.line.contains('\u{0001}'));
    assert_eq!(output.line.lines().count(), 1);

    let custom = Lograge::new()
        .include_base(false)
        .custom_field("ctrl", "\u{0000}\u{001b}")
        .format(&request);
    assert_eq!(custom.line, "ctrl=\"\\u0000\\u001b\"");
}

#[test]
fn unicode_and_single_quotes_are_handled() {
    let request = RequestLog::new("GET", "/café au lait", 200, 1)
        .param("who", "it's")
        .param("city", "München");
    let output = Lograge::new().format(&request);
    assert_eq!(
        output.line,
        "method=GET path=\"/café au lait\" status=200 duration_ms=1 params=\"who=it's city=München\""
    );
}

#[test]
fn custom_fields_append_in_order_and_can_repeat() {
    let request = RequestLog::new("GET", "/posts", 500, 7);
    let output = Lograge::new()
        .custom_field("app", "web")
        .custom_field("app", "api")
        .custom_field("empty", "")
        .format(&request);
    assert_eq!(output.level, LogLevel::Error);
    assert_eq!(
        output.line,
        "method=GET path=/posts status=500 duration_ms=7 app=web app=api empty=\"\""
    );
    let only_custom = Lograge::new()
        .include_base(false)
        .custom_field("app", "web")
        .format(&request);
    assert_eq!(only_custom.line, "app=web");
    assert_eq!(only_custom.level, LogLevel::Error);
}

#[test]
fn filters_do_not_change_path_custom_fields_or_request() {
    let request = RequestLog::new("GET", "/password=secret", 200, 1)
        .param("password", "secret")
        .param("page", "2");
    let snapshot = request.clone();
    let output = Lograge::new()
        .filter_param("password")
        .custom_field("password", "secret")
        .format(&request);
    assert_eq!(
        output.line,
        "method=GET path=\"/password=secret\" status=200 duration_ms=1 params=\"password=[FILTERED] page=2\" password=secret"
    );
    assert_eq!(request, snapshot);
    assert_eq!(
        Lograge::new().format(&request),
        Lograge::new().format(&request)
    );
}

#[test]
fn default_and_new_match_and_fields_are_public() {
    let formatter = Lograge::default();
    assert_eq!(formatter, Lograge::new());
    assert!(formatter.filter_params.is_empty());
    assert!(formatter.custom_fields.is_empty());
    assert!(formatter.include_base);
    let request = RequestLog::new("GET", "/", 200, 1);
    let no_base = Lograge::new().include_base(false);
    assert_eq!(no_base.format(&request).line, "");
    let request = RequestLog::new("GET", "/", 200, 1)
        .remote_ip("::1")
        .request_id("id");
    assert_eq!(
        Lograge::new().format(&request).line,
        "method=GET path=/ status=200 duration_ms=1 remote_ip=::1 request_id=id"
    );
}

#[test]
fn request_builders_append_params_and_replace_optional_fields() {
    let request = RequestLog::new("PUT", "/a", 201, 9)
        .remote_ip("1.1.1.1")
        .remote_ip("2.2.2.2")
        .request_id("first")
        .request_id("second")
        .param("k", "1")
        .param("k", "2");
    assert_eq!(request.remote_ip.as_deref(), Some("2.2.2.2"));
    assert_eq!(request.request_id.as_deref(), Some("second"));
    assert_eq!(
        request.params,
        vec![
            ("k".to_string(), "1".to_string()),
            ("k".to_string(), "2".to_string())
        ]
    );
    let line = Lograge::new().format(&request).line;
    assert!(line.starts_with("method=PUT path=/a status=201 duration_ms=9 remote_ip=2.2.2.2 request_id=second params=\"k=1 k=2\""));
}
