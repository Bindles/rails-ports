import re
from pathlib import Path


def replace_one(path, old, new):
    p = Path(path)
    s = p.read_text(encoding="utf-8")
    if old not in s:
        raise SystemExit(f"{path}: pattern not found: {old!r}")
    p.write_text(s.replace(old, new, 1), encoding="utf-8")


p = Path("crates/vcr/src/lib.rs")
s = p.read_text(encoding="utf-8")
old_all = "RecordMode::All if !self.recorded_any =>"
if old_all not in s:
    raise SystemExit("vcr: All guard not found")
s = s.replace(old_all, "RecordMode::All =>", 1)
old_mark = "let mut matched_used = false;"
if old_mark not in s:
    raise SystemExit("vcr: mark not found")
s = s.replace(
    old_mark,
    "let mut matching_request = request.clone();\n"
    "        matching_request\n"
    "            .headers\n"
    "            .retain(|name, _| !self.is_filtered(name));\n"
    "        let mut matched_used = false;",
    1,
)
old_match = "if !matches(&interaction.request, request, &self.matchers) {"
if old_match not in s:
    raise SystemExit("vcr: match call not found")
s = s.replace(
    old_match,
    "if !matches(&interaction.request, &matching_request, &self.matchers) {",
    1,
)
p.write_text(s, encoding="utf-8")

replace_one(
    "crates/public-activity/src/lib.rs",
    '[0].parameter("title")',
    '[0].parameter_value("title")',
)

p = Path("crates/omniauth/src/lib.rs")
s = p.read_text(encoding="utf-8")
old_cb = 'let auth = registry.callback("mock", &HashMap::new(), &session).unwrap();'
if old_cb not in s:
    raise SystemExit("omniauth: callback line not found")
new_cb = (
    "let mut params = HashMap::new();\n"
    '//! params.insert("state".to_string(), "s-1".to_string());\n'
    '//! let auth = registry.callback("mock", &params, &session).unwrap();'
)
s = s.replace(old_cb, new_cb, 1)
p.write_text(s, encoding="utf-8")
print("patched vcr, omniauth and public-activity")
