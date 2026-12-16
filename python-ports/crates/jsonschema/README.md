# jsonschema

JSON Schema compilation and validation for a practical draft 7 / 2020-12
keyword subset, shaped like the Python `jsonschema` package: local `$ref`,
recursive schemas, deterministic first-failure paths and messages.

**Ports:** jsonschema (PyPI: `jsonschema`)

Online: [GitHub][port-repo] · [Docs][port-docs] ·
[How and why][port-blog] · [Map][port-map].

## Install

This crate is part of the local `python-ports` workspace and is not on crates.io yet. Inside this workspace use a path dependency; the standalone GitHub repository installs from git:

```toml
[dependencies]
jsonschema = { path = "../python-ports/crates/jsonschema" }
```

Dependencies: `serde_json`, `regex`, `thiserror`.

## Quick start

```rust
use jsonschema::{validate, Schema};
use serde_json::json;

fn main() {
    let schema = json!({
        "type": "object",
        "required": ["name"],
        "properties": {
            "name": {"type": "string", "minLength": 1},
            "age": {"type": "integer", "minimum": 0}
        }
    });

    let compiled = Schema::compile(&schema).expect("the schema is valid");
    assert!(compiled.validate(&json!({"name": "Ada", "age": 36})).is_ok());

    let failure = compiled.validate(&json!({"name": 7})).unwrap_err();
    assert_eq!(failure.path, "$.name");
    assert_eq!(failure.message, "is not of type \"string\"");
    assert_eq!(failure.to_string(), "$.name: is not of type \"string\"");

    // One-call helper: compile and validate.
    let failure = validate(&schema, &json!({"age": 1})).unwrap_err();
    assert_eq!(failure.to_string(), "$: missing required property 'name'");
}
```

## API

| Item | Description |
|---|---|
| `Schema::compile(&Value) -> Result<Schema, SchemaError>` | Validate keyword shapes, resolve local `$ref`s, compile regexes. |
| `Schema::validate(&Value) -> Result<(), ValidationFailure>` | Validate an instance; returns the first failure. |
| `validate(&Value, &Value) -> Result<(), ValidationFailure>` | Compile and validate in one call. Schema errors become a failure at `$` whose message starts `invalid schema:`. |
| `ValidationFailure { path, message }` | First failure; `Display` is `<path>: <message>`; implements `Error`. |
| `SchemaError::InvalidSchema(String)` | Malformed keyword value, unknown type name, invalid regex, non-schema in a schema position, or bad `$ref` target. |
| `SchemaError::UnknownRef(String)` | Remote reference, unsupported reference form, or pointer that does not resolve in the root schema. |
| `SchemaError::RecursionLimit` | Inline schema nesting is deeper than 128 levels. |

### Supported keywords

- **Any instance:** `type` (`null`, `boolean`, `object`, `array`, `number`,
  `string`, `integer`; `integer` accepts whole numbers such as `1.0`), `enum`,
  `const`, `$ref`, `allOf`, `anyOf`, `oneOf`, `not`, `if`/`then`/`else`.
- **Objects:** `required`, `properties`, `patternProperties`,
  `additionalProperties` (boolean or schema), `propertyNames`,
  `minProperties`, `maxProperties`.
- **Arrays:** `items` (schema, or an array of schemas in draft 7 tuple form),
  `prefixItems`, `additionalItems` (draft 7 tuple tail only; ignored with a
  single-schema `items` or with `prefixItems`), `minItems`, `maxItems`,
  `uniqueItems`, `contains`.
- **Strings:** `minLength`, `maxLength` (Unicode scalar values), `pattern`
  (unanchored search).
- **Numbers:** `multipleOf` (must be greater than 0), `minimum`, `maximum`,
  `exclusiveMinimum`, `exclusiveMaximum` (numeric form only).
- **Boolean schemas:** `true` accepts everything; `false` rejects with
  `schema is false`.
- **References:** `$ref` values `#` and `#/...` JSON Pointers into the root
  schema (`~0` and `~1` unescaping). `#/$defs/...` and `#/definitions/...` are
  the common targets; any existing location in the root works. Sibling
  keywords of `$ref` are **ignored**, as in draft 7. `$defs` and
  `definitions` entries are validated eagerly even when never referenced.
- **Ignored:** `format` (annotation only) and annotation/unknown keywords
  (`title`, `description`, `default`, `$schema`, `$id`, `$comment`, and any
  keyword not listed above).

### Order of checks

The first failure wins. For every schema node:

1. `type` — a mismatch stops all further checks for that node.
2. `const`, then `enum`.
3. `$ref`, `allOf`, `anyOf`, `oneOf`, `not`, `if`/`then`/`else` (in that
   order; a child failure propagates with its own path and message).
4. Type-specific checks, only when the instance has that JSON type:
   - **object:** `required` (schema order), `propertyNames` (keys in sorted
     order), per-key checks in sorted key order (`properties`, then every
     matching `patternProperties` in sorted pattern order, then
     `additionalProperties` when nothing else matched), `minProperties`,
     `maxProperties`.
   - **array:** `minItems`, `maxItems`, `uniqueItems`, then positional checks
     (`prefixItems`, tuple or single `items`, `additionalItems`), then
     `contains`.
   - **string:** `minLength`, `maxLength`, `pattern`.
   - **number:** `multipleOf`, `minimum`, `maximum`, `exclusiveMinimum`,
     `exclusiveMaximum`.
   - **boolean / null:** no type-specific keywords.

Keywords that do not apply to the instance type are ignored (`minimum` on a
string passes, `required` on an array passes, and so on).

### Failure paths

Root is `$`. Object members append `.key` when the key matches
`[A-Za-z_][A-Za-z0-9_]*`; other keys append `['key']` with `'` escaped as
`\'`. Array elements append `[N]`. Examples: `$.user.profile.email`,
`$.users[2].email`, `$['first-name']`, `$['it\'s']`, `$[0].a[1]`.

### Messages

| Keyword | Message |
|---|---|
| `type` (one) | `is not of type "string"` |
| `type` (many) | `is not of types "string", "null"` |
| `false` schema | `schema is false` |
| `const` | `value does not equal const <json>` |
| `enum` | `value is not one of the enum values` |
| `anyOf` | `value does not match any schema in anyOf` |
| `oneOf` (0 matches) | `value does not match any schema in oneOf` |
| `oneOf` (N matches) | `value matches more than one schema in oneOf (N matches)` |
| `not` | `value must not match the schema in not` |
| `required` | `missing required property 'name'` |
| `propertyNames` | `property name is invalid: <inner message>` |
| `minProperties` | `object has N properties, fewer than the minimum of M` |
| `maxProperties` | `object has N properties, more than the maximum of M` |
| `minItems` | `array has N items, fewer than the minimum of M` |
| `maxItems` | `array has N items, more than the maximum of M` |
| `uniqueItems` | `array items must be unique (items at index I and J are equal)` |
| `contains` | `array does not contain any matching items` |
| `minLength` | `string is shorter than the minimum length of M` |
| `maxLength` | `string is longer than the maximum length of M` |
| `pattern` | `string does not match pattern "<pattern>"` |
| `multipleOf` | `number is not a multiple of M` |
| `minimum` | `number is less than the minimum of M` |
| `maximum` | `number is greater than the maximum of M` |
| `exclusiveMinimum` | `number is less than or equal to the exclusive minimum of M` |
| `exclusiveMaximum` | `number is greater than or equal to the exclusive maximum of M` |
| recursion guard | `recursion limit exceeded` |

`SchemaError` messages: `invalid schema: <detail>`, `unknown $ref: <ref>`,
`schema nesting exceeds the compile depth limit of 128 levels`.

## Behaviour notes and divergences

- `integer` accepts JSON numbers with zero fractional part, so `1.0` is an
  integer (like the Python package's `integer` type checker).
- `enum` and `const` use deep JSON equality over the whole value (arrays and
  objects included). Numbers compare by JSON representation (`1` and `1.0`
  are different `serde_json::Value`s). An empty `enum` array is accepted at
  compile time and rejects every instance.
- `minProperties`, `maxProperties`, `minItems`, `maxItems`, `minLength`,
  `maxLength` require non-negative whole numbers (whole floats such as `2.0`
  are accepted). `uniqueItems` must be a boolean.
- `pattern` and `patternProperties` use `regex::Regex` and `is_match`, which
  is an unanchored search like Python's `re.search`. An invalid regex is
  `SchemaError::InvalidSchema` mentioning `invalid regex`.
- A `patternProperties` entry is checked for every matching property; when a
  key matches `properties` and one or more patterns, all of those schemas are
  applied. `additionalProperties` applies only when the key is not in
  `properties` and matches no pattern.
- `propertyNames` validates each property name as a JSON string value, in
  sorted key order. A failure uses the member's path and wraps the inner
  message as `property name is invalid: <inner message>`.
- Array keywords: `prefixItems` applies positionally; with `prefixItems`, a
  non-array `items` schema applies to indices at and beyond the prefix, and an
  array `items` is rejected at compile time. Without `prefixItems`, an array
  `items` is the draft 7 tuple and `additionalItems` applies beyond it. A
  single-schema `items` validates every element and ignores `additionalItems`
  (its shape is still checked); `additionalItems` is likewise ignored when
  `prefixItems` is used with a single-schema `items`, though an invalid shape
  such as `5` is still rejected at compile time.
- `contains` requires at least one matching element; `minContains` and
  `maxContains` are not implemented.
- `required` names need not be unique; names are checked in the order given in
  the schema array. `properties` keys are checked in sorted key order.
- `$ref` targets are resolved inside the root schema only, at compile time.
  A `$ref` node ignores all sibling keywords, including `$defs`; the target
  pointer is still resolved against the raw root document, so a root object of
  the form `{"$defs": {...}, "$ref": "#/$defs/x"}` works. Unresolvable or
  non-local references give `SchemaError::UnknownRef`; a resolved target that
  is not an object or boolean schema gives `SchemaError::InvalidSchema`.
- Eager compilation of `$defs` and `definitions` means a malformed or
  unresolvable entry is reported even if nothing references it.
- Recursive schemas are supported. Cyclic references are allowed at compile
  time; validation counts nested `$ref` expansions and fails with
  `recursion limit exceeded` once 64 expansions are already active (so the
  65th fails).
- `validate(schema, instance)` cannot return `SchemaError`; compile errors are
  reported as a `ValidationFailure` at path `$` with a message starting
  `invalid schema:`. Use `Schema::compile` to get the typed error.
- Numeric bounds are compared as IEEE-754 doubles; integers beyond 2^53 can
  lose precision. `1` and `1.0` compare equal for bounds and `multipleOf`.
- `multipleOf` treats a number as a multiple when
  `|value / multiple - round(value / multiple)| <= 1e-9`, which handles
  binary floating-point cases such as `0.3` with `multipleOf: 0.1` while
  rejecting values off by more than the tolerance. A non-finite quotient
  fails.

## Limits

- Local `$ref` only: no remote schemas, no network, no `$id` base-URI
  resolution, no `$anchor`/`$dynamicRef`, and no percent-decoding of pointer
  tokens.
- Regex syntax is the `regex` crate's: no look-around, backreferences or
  `\Z`-style Python specifics.
- Not implemented and ignored if present: `minContains`, `maxContains`,
  `dependentRequired`, `dependentSchemas`, `unevaluatedProperties`,
  `unevaluatedItems`, `contentEncoding`, `contentMediaType`,
  `contentSchema`, `propertyDependencies`, and draft 7 boolean
  `exclusiveMinimum`/`exclusiveMaximum` (booleans are rejected as
  `InvalidSchema`).
- `format` is an annotation only; no format validators are provided.
- Inline schema nesting is limited to 128 levels (`SchemaError::RecursionLimit`
  beyond that, which also keeps compilation safe on small thread stacks).
  Validation allows at most 64 nested `$ref` expansions.
- Object keys and instances are held in memory as `serde_json::Value`; there
  is no streaming or borrowed validation API.
- No `iter_errors`-style collection: validation stops at the first failure.

## Tests

From the repository root:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cd python-ports
CARGO_TARGET_DIR=/tmp/py-target/jsonschema cargo test -p jsonschema --all-features --locked --offline
```

The suite (53 integration tests with over 250 assertions, plus 1 doctest)
covers every keyword's pass and fail cases, nested paths and odd keys, every
type name and integer `1.0`, enum/const deep equality, patternProperties and
additionalProperties interaction, propertyNames, tuples and prefixItems,
ignored `additionalItems` with shape validation, uniqueItems, contains,
numeric bounds, multipleOf tolerance, order of checks,
boolean schemas, local `$ref` to `$defs`/`definitions` with escaped pointer
tokens, sibling ignoring, ref chains and forward pointers, unknown/invalid
refs, eager definition validation, recursion limits (validation and compile),
ignored keywords, the free `validate` helper, error Display/Error traits, and
the crate documentation example.

## License

MIT. See the workspace [LICENSE](../../LICENSE).

[port-repo]: https://github.com/Bindles/jsonschema
[port-docs]: https://bindles-rust-ports-7k5h3q.freebuff.site/docs/jsonschema
[port-blog]: https://bindles-rust-ports-7k5h3q.freebuff.site/blog/jsonschema-how-and-why
[port-map]: https://github.com/Bindles/bindles#rust-ports-rustports
