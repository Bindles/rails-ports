use lograge::{LogLevel, Lograge, RequestLog};

#[test]
fn formats_base_fields_in_order() {
    let request = RequestLog::new("GET", "/posts", 200, 12)
        .remote_ip("1.2.3.4")
        .request_id("req-1")
        .param("page", "2");
    let output = Lograge::new().format(&request);
    assert_eq!(output.level, LogLevel::Info);
    assert_eq!(
        output.line,
        "method=GET path=/posts status=200 duration_ms=12 remote_ip=1.2.3.4 request_id=req-1 params=\"page=2\""
    );
}

#[test]
fn filters_params_and_applies_levels() {
    let request = RequestLog::new("POST", "/login", 422, 5)
        .param("email", "ada@example.test")
        .param("password", "secret");
    let output = Lograge::new().filter_param("password").format(&request);
    assert_eq!(output.level, LogLevel::Warn);
    assert!(output
        .line
        .contains("params=\"email=ada@example.test password=[FILTERED]\""));
    assert!(!output.line.contains("secret"));
    assert_eq!(Lograge::level_for(200), LogLevel::Info);
    assert_eq!(Lograge::level_for(302), LogLevel::Info);
    assert_eq!(Lograge::level_for(404), LogLevel::Warn);
    assert_eq!(Lograge::level_for(500), LogLevel::Error);
    assert_eq!(LogLevel::Error.as_str(), "error");
}

#[test]
fn custom_fields_quoting_and_base_toggle() {
    let request = RequestLog::new("GET", "/posts", 500, 7);
    let output = Lograge::new()
        .include_base(false)
        .custom_field("app", "web")
        .custom_field("env", "prod blue")
        .custom_field("note", "a \"b\"\nc")
        .format(&request);
    assert_eq!(output.level, LogLevel::Error);
    assert_eq!(
        output.line,
        "app=web env=\"prod blue\" note=\"a \\\"b\\\"\\nc\""
    );
    let full = Lograge::new().custom_field("app", "web").format(&request);
    assert_eq!(
        full.line,
        "method=GET path=/posts status=500 duration_ms=7 app=web"
    );
}
