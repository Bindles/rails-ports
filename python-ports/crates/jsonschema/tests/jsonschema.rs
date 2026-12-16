use jsonschema::{validate, Schema, SchemaError, ValidationFailure};
use serde_json::{json, Value};

fn compiled(schema: Value) -> Schema {
    Schema::compile(&schema).unwrap_or_else(|error| panic!("schema should compile: {error}"))
}

fn ok(schema: Value, instance: Value) {
    let label = schema.clone();
    let schema = compiled(schema);
    assert_eq!(
        schema.validate(&instance),
        Ok(()),
        "schema {label} should accept {instance}"
    );
}

fn err(schema: Value, instance: Value, path: &str, message: &str) -> ValidationFailure {
    let label = schema.clone();
    let schema = compiled(schema);
    let failure = match schema.validate(&instance) {
        Ok(()) => panic!("schema {label} should reject {instance}"),
        Err(failure) => failure,
    };
    assert_eq!(
        failure.path, path,
        "path mismatch for schema {label} with {instance}: {failure}"
    );
    assert_eq!(
        failure.message, message,
        "message mismatch for schema {label} with {instance}: {failure}"
    );
    failure
}

fn schema_err(schema: Value) -> SchemaError {
    match Schema::compile(&schema) {
        Ok(_) => panic!("schema {schema} should be rejected"),
        Err(error) => error,
    }
}

fn assert_invalid(schema: Value) {
    match schema_err(schema.clone()) {
        SchemaError::InvalidSchema(message) => {
            assert!(!message.is_empty(), "empty message for {schema}");
        }
        other => panic!("expected InvalidSchema for {schema}, got {other:?}"),
    }
}

fn assert_error<E: std::error::Error + Send + Sync + 'static>() {}

#[test]
fn boolean_schemas() {
    ok(json!(true), json!(null));
    ok(json!(true), json!({"a": [1, 2]}));
    ok(json!(true), json!("anything"));

    err(json!(false), json!(1), "$", "schema is false");
    err(json!(false), json!(null), "$", "schema is false");
    err(json!(false), json!({}), "$", "schema is false");

    assert_invalid(json!(5));
    assert_invalid(json!("not a schema"));
    assert_invalid(json!([]));
    assert_invalid(json!(null));
}

#[test]
fn primitive_and_container_types() {
    ok(json!({"type": "string"}), json!("abc"));
    err(
        json!({"type": "string"}),
        json!(5),
        "$",
        "is not of type \"string\"",
    );
    err(
        json!({"type": "string"}),
        json!(null),
        "$",
        "is not of type \"string\"",
    );

    ok(json!({"type": "number"}), json!(1));
    ok(json!({"type": "number"}), json!(1.5));
    err(
        json!({"type": "number"}),
        json!("1"),
        "$",
        "is not of type \"number\"",
    );

    ok(json!({"type": "boolean"}), json!(true));
    ok(json!({"type": "boolean"}), json!(false));
    err(
        json!({"type": "boolean"}),
        json!(0),
        "$",
        "is not of type \"boolean\"",
    );

    ok(json!({"type": "null"}), json!(null));
    err(
        json!({"type": "null"}),
        json!(false),
        "$",
        "is not of type \"null\"",
    );

    ok(json!({"type": "object"}), json!({"a": 1}));
    err(
        json!({"type": "object"}),
        json!([1]),
        "$",
        "is not of type \"object\"",
    );

    ok(json!({"type": "array"}), json!([1, 2]));
    err(
        json!({"type": "array"}),
        json!({"a": 1}),
        "$",
        "is not of type \"array\"",
    );
}

#[test]
fn integer_accepts_whole_numbers() {
    let schema = json!({"type": "integer"});
    ok(schema.clone(), json!(1));
    ok(schema.clone(), json!(1.0));
    ok(schema.clone(), json!(-7));
    ok(schema.clone(), json!(0));
    ok(schema.clone(), json!(1000.0));
    err(
        schema.clone(),
        json!(1.5),
        "$",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!(-0.25),
        "$",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!("1"),
        "$",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!(true),
        "$",
        "is not of type \"integer\"",
    );
    err(schema, json!(null), "$", "is not of type \"integer\"");
    // A "number" schema also accepts whole numbers.
    ok(json!({"type": "number"}), json!(1.0));
}

#[test]
fn type_unions_and_mismatch_stops_further_checks() {
    let union = json!({"type": ["string", "null"]});
    ok(union.clone(), json!("x"));
    ok(union.clone(), json!(null));
    err(
        union.clone(),
        json!(1),
        "$",
        "is not of types \"string\", \"null\"",
    );
    err(
        union,
        json!(false),
        "$",
        "is not of types \"string\", \"null\"",
    );

    // A type mismatch is reported before const and string checks.
    let schema = json!({"type": "string", "const": "x", "minLength": 5});
    err(schema.clone(), json!(1), "$", "is not of type \"string\"");
    err(
        schema.clone(),
        json!("y"),
        "$",
        "value does not equal const \"x\"",
    );
    err(
        schema,
        json!("x"),
        "$",
        "string is shorter than the minimum length of 5",
    );

    let mixed = json!({"type": ["integer", "string"]});
    ok(mixed.clone(), json!(2));
    ok(mixed.clone(), json!("two"));
    err(
        mixed,
        json!(2.5),
        "$",
        "is not of types \"integer\", \"string\"",
    );
}

#[test]
fn type_schema_errors() {
    assert_invalid(json!({"type": "bogus"}));
    assert_invalid(json!({"type": 5}));
    assert_invalid(json!({"type": []}));
    assert_invalid(json!({"type": ["string", "string"]}));
    assert_invalid(json!({"type": ["string", 1]}));
    assert_invalid(json!({"type": ["string", "null", "string"]}));
    assert_invalid(json!({"type": true}));
    assert_invalid(json!({"type": {"a": 1}}));
    let error = schema_err(json!({"type": "bogus"}));
    assert!(error.to_string().contains("unknown type `bogus`"));
}

#[test]
fn const_checks_deep_equality() {
    let number = json!({"const": 5});
    ok(number.clone(), json!(5));
    err(
        number.clone(),
        json!(4),
        "$",
        "value does not equal const 5",
    );

    let null = json!({"const": null});
    ok(null.clone(), json!(null));
    err(null, json!(0), "$", "value does not equal const null");

    let text = json!({"const": "hi"});
    ok(text.clone(), json!("hi"));
    err(text, json!("bye"), "$", "value does not equal const \"hi\"");

    let nested = json!({"const": {"a": [1, 2]}});
    ok(nested.clone(), json!({"a": [1, 2]}));
    err(
        nested.clone(),
        json!({"a": [2, 1]}),
        "$",
        "value does not equal const {\"a\":[1,2]}",
    );
    err(
        nested.clone(),
        json!({"a": [1, 2], "b": 3}),
        "$",
        "value does not equal const {\"a\":[1,2]}",
    );
    err(
        nested,
        json!({"a": [1, 3]}),
        "$",
        "value does not equal const {\"a\":[1,2]}",
    );

    let boolean = json!({"const": true});
    ok(boolean.clone(), json!(true));
    err(
        boolean,
        json!(false),
        "$",
        "value does not equal const true",
    );
}

#[test]
fn enum_checks_deep_equality() {
    let schema = json!({"enum": ["a", "b", 1, null, [1, 2], {"x": true}]});
    for accepted in [
        json!("a"),
        json!("b"),
        json!(1),
        json!(null),
        json!([1, 2]),
        json!({"x": true}),
    ] {
        ok(schema.clone(), accepted);
    }
    err(
        schema.clone(),
        json!("c"),
        "$",
        "value is not one of the enum values",
    );
    err(
        schema.clone(),
        json!(2),
        "$",
        "value is not one of the enum values",
    );
    err(
        schema.clone(),
        json!([2, 1]),
        "$",
        "value is not one of the enum values",
    );
    err(
        schema.clone(),
        json!({"x": false}),
        "$",
        "value is not one of the enum values",
    );
    err(
        schema,
        json!({"x": true, "y": 1}),
        "$",
        "value is not one of the enum values",
    );

    err(
        json!({"enum": []}),
        json!(1),
        "$",
        "value is not one of the enum values",
    );
    assert_invalid(json!({"enum": "a"}));
    assert_invalid(json!({"enum": {"a": 1}}));
    assert_invalid(json!({"enum": 5}));
}

#[test]
fn required_and_nested_property_paths() {
    let schema = json!({
        "type": "object",
        "required": ["name", "age"],
        "properties": {
            "name": {"type": "string"},
            "age": {"type": "integer"}
        }
    });
    ok(schema.clone(), json!({"name": "Ada", "age": 36}));
    ok(
        schema.clone(),
        json!({"name": "Ada", "age": 36, "extra": true}),
    );
    err(
        schema.clone(),
        json!({}),
        "$",
        "missing required property 'name'",
    );
    err(
        schema.clone(),
        json!({"name": "Ada"}),
        "$",
        "missing required property 'age'",
    );
    err(
        schema.clone(),
        json!({"name": 7, "age": 36}),
        "$.name",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!({"name": "Ada", "age": "36"}),
        "$.age",
        "is not of type \"integer\"",
    );
    ok(schema, json!({"age": 0, "name": ""}));

    // Required names are checked in schema order.
    let ordered = json!({"required": ["zebra", "alpha"]});
    err(
        ordered.clone(),
        json!({}),
        "$",
        "missing required property 'zebra'",
    );
    err(
        ordered.clone(),
        json!({"zebra": 1}),
        "$",
        "missing required property 'alpha'",
    );
    ok(ordered, json!({"alpha": 1, "zebra": 2}));

    let nested = json!({
        "type": "object",
        "properties": {
            "user": {
                "type": "object",
                "properties": {
                    "profile": {
                        "type": "object",
                        "properties": {"email": {"type": "string"}}
                    }
                }
            }
        }
    });
    ok(
        nested.clone(),
        json!({"user": {"profile": {"email": "a@b.c"}}}),
    );
    ok(nested.clone(), json!({}));
    let failure = err(
        nested,
        json!({"user": {"profile": {"email": 5}}}),
        "$.user.profile.email",
        "is not of type \"string\"",
    );
    assert_eq!(
        failure.to_string(),
        "$.user.profile.email: is not of type \"string\""
    );
}

#[test]
fn path_formatting_for_odd_keys() {
    let schema = json!({
        "properties": {
            "first-name": {"type": "number"},
            "it's": {"type": "integer"},
            "123": {"type": "boolean"},
            "with space": {"type": "string"},
            "_private": {"type": "string"}
        }
    });
    err(
        schema.clone(),
        json!({"first-name": "x"}),
        "$['first-name']",
        "is not of type \"number\"",
    );
    err(
        schema.clone(),
        json!({"it's": "x"}),
        "$['it\\'s']",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!({"123": "x"}),
        "$['123']",
        "is not of type \"boolean\"",
    );
    err(
        schema.clone(),
        json!({"with space": 1}),
        "$['with space']",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!({"_private": 1}),
        "$._private",
        "is not of type \"string\"",
    );
    ok(
        schema,
        json!({"_ok_id9": "anything", "First": {"x": 1}, "": true}),
    );
}

#[test]
fn properties_are_optional_and_additional_properties() {
    let open = json!({"type": "object", "properties": {"a": {"type": "integer"}}});
    ok(open.clone(), json!({}));
    ok(open.clone(), json!({"b": "anything"}));
    err(open, json!({"a": "x"}), "$.a", "is not of type \"integer\"");

    let strict = json!({
        "type": "object",
        "properties": {"a": {"type": "integer"}},
        "additionalProperties": false
    });
    ok(strict.clone(), json!({}));
    ok(strict.clone(), json!({"a": 1}));
    err(strict.clone(), json!({"b": 2}), "$.b", "schema is false");
    err(
        strict.clone(),
        json!({"a": 1, "b": 2}),
        "$.b",
        "schema is false",
    );
    // Keys are checked in sorted order: "a" fails before "z".
    err(
        strict.clone(),
        json!({"z": 1, "a": "x"}),
        "$.a",
        "is not of type \"integer\"",
    );
    // Required checks run before property checks.
    let required_first = json!({
        "required": ["a"],
        "properties": {"b": {"type": "string"}}
    });
    err(
        required_first,
        json!({"b": 1}),
        "$",
        "missing required property 'a'",
    );

    let typed = json!({
        "properties": {"a": {"type": "integer"}},
        "additionalProperties": {"type": "string"}
    });
    ok(typed.clone(), json!({"a": 1, "b": "ok"}));
    err(
        typed.clone(),
        json!({"a": 1, "b": 2}),
        "$.b",
        "is not of type \"string\"",
    );
    err(
        typed,
        json!({"a": "no"}),
        "$.a",
        "is not of type \"integer\"",
    );
}

#[test]
fn pattern_properties_and_additional_properties_interaction() {
    let schema = json!({
        "type": "object",
        "patternProperties": {
            "^S_": {"type": "string"},
            "_x$": {"type": "integer"}
        },
        "additionalProperties": false
    });
    ok(schema.clone(), json!({}));
    ok(schema.clone(), json!({"S_a": "ok"}));
    ok(schema.clone(), json!({"a_x": 3}));
    err(
        schema.clone(),
        json!({"S_a": 1}),
        "$.S_a",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!({"a_x": "s"}),
        "$.a_x",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!({"other": 1}),
        "$.other",
        "schema is false",
    );
    // "S_x" matches both patterns, so both schemas apply in pattern order.
    err(
        schema.clone(),
        json!({"S_x": 5}),
        "$.S_x",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!({"S_x": "5"}),
        "$.S_x",
        "is not of type \"integer\"",
    );
    ok(schema.clone(), json!({"S_ok": "ok", "other_x": 1}));
    err(
        schema,
        json!({"S_x": true}),
        "$.S_x",
        "is not of type \"string\"",
    );
}

#[test]
fn pattern_properties_combine_with_properties() {
    let schema = json!({
        "properties": {"S_a": {"minLength": 3}},
        "patternProperties": {"^S_": {"maxLength": 1}},
        "additionalProperties": false
    });
    ok(schema.clone(), json!({"S_b": "x"}));
    ok(schema.clone(), json!({}));
    // Property schema fails first (1), then the pattern schema.
    err(
        schema.clone(),
        json!({"S_a": "ab"}),
        "$.S_a",
        "string is shorter than the minimum length of 3",
    );
    err(
        schema.clone(),
        json!({"S_a": "abcd"}),
        "$.S_a",
        "string is longer than the maximum length of 1",
    );
    err(
        schema.clone(),
        json!({"S_b": "xy"}),
        "$.S_b",
        "string is longer than the maximum length of 1",
    );
    err(schema, json!({"T_b": "x"}), "$.T_b", "schema is false");
}

#[test]
fn property_names_checked() {
    let schema = json!({"propertyNames": {"pattern": "^[a-z]+$"}});
    ok(schema.clone(), json!({}));
    ok(schema.clone(), json!({"abc": 1, "xyz": "anything"}));
    err(
        schema.clone(),
        json!({"Abc": 1}),
        "$.Abc",
        "property name is invalid: string does not match pattern \"^[a-z]+$\"",
    );
    err(
        schema.clone(),
        json!({"BAD-KEY": 1}),
        "$['BAD-KEY']",
        "property name is invalid: string does not match pattern \"^[a-z]+$\"",
    );
    err(
        schema,
        json!({"ok": 1, "NotOk": 2}),
        "$.NotOk",
        "property name is invalid: string does not match pattern \"^[a-z]+$\"",
    );

    let lengths = json!({"propertyNames": {"minLength": 2, "maxLength": 3}});
    ok(lengths.clone(), json!({"ab": 1, "abc": 2}));
    err(
        lengths.clone(),
        json!({"a": 1}),
        "$.a",
        "property name is invalid: string is shorter than the minimum length of 2",
    );
    err(
        lengths,
        json!({"abcd": 1}),
        "$.abcd",
        "property name is invalid: string is longer than the maximum length of 3",
    );
}

#[test]
fn min_and_max_properties() {
    let schema = json!({"type": "object", "minProperties": 2, "maxProperties": 3});
    ok(schema.clone(), json!({"a": 1, "b": 2}));
    ok(schema.clone(), json!({"a": 1, "b": 2, "c": 3}));
    err(
        schema.clone(),
        json!({}),
        "$",
        "object has 0 properties, fewer than the minimum of 2",
    );
    err(
        schema.clone(),
        json!({"a": 1}),
        "$",
        "object has 1 properties, fewer than the minimum of 2",
    );
    err(
        schema.clone(),
        json!({"a": 1, "b": 2, "c": 3, "d": 4}),
        "$",
        "object has 4 properties, more than the maximum of 3",
    );
    ok(json!({"minProperties": 0}), json!({}));
    ok(json!({"minProperties": 2}), json!({"x": 1, "y": 2}));
    ok(json!({"type": "array", "minProperties": 2}), json!([1]));
    err(
        json!({"maxProperties": 0}),
        json!({"a": 1}),
        "$",
        "object has 1 properties, more than the maximum of 0",
    );
}

#[test]
fn object_schema_keyword_errors() {
    assert_invalid(json!({"required": "name"}));
    assert_invalid(json!({"required": ["name", 1]}));
    assert_invalid(json!({"required": {"name": true}}));
    assert_invalid(json!({"properties": []}));
    assert_invalid(json!({"properties": {"a": 5}}));
    assert_invalid(json!({"patternProperties": []}));
    assert_invalid(json!({"patternProperties": {"a": 5}}));
    let regex_error = schema_err(json!({"patternProperties": {"(": {"type": "string"}}}));
    assert!(
        matches!(regex_error, SchemaError::InvalidSchema(message) if message.contains("invalid regex"))
    );
    assert_invalid(json!({"additionalProperties": "no"}));
    assert_invalid(json!({"additionalProperties": 5}));
    assert_invalid(json!({"propertyNames": 7}));
    assert_invalid(json!({"propertyNames": "name"}));
    assert_invalid(json!({"minProperties": -1}));
    assert_invalid(json!({"minProperties": 1.5}));
    assert_invalid(json!({"minProperties": "2"}));
    assert_invalid(json!({"maxProperties": -3}));
    assert_invalid(json!({"maxProperties": true}));
}

#[test]
fn min_and_max_items() {
    let schema = json!({"type": "array", "minItems": 2, "maxItems": 3});
    ok(schema.clone(), json!([1, 2]));
    ok(schema.clone(), json!([1, 2, 3]));
    err(
        schema.clone(),
        json!([]),
        "$",
        "array has 0 items, fewer than the minimum of 2",
    );
    err(
        schema.clone(),
        json!([1]),
        "$",
        "array has 1 items, fewer than the minimum of 2",
    );
    err(
        schema.clone(),
        json!([1, 2, 3, 4]),
        "$",
        "array has 4 items, more than the maximum of 3",
    );
    // minItems runs before uniqueItems.
    let order = json!({"type": "array", "minItems": 5, "uniqueItems": true});
    err(
        order,
        json!([1, 1]),
        "$",
        "array has 2 items, fewer than the minimum of 5",
    );
    ok(json!({"minItems": 0}), json!([]));
    assert_invalid(json!({"minItems": -1}));
    assert_invalid(json!({"minItems": 1.5}));
    assert_invalid(json!({"maxItems": "2"}));
    assert_invalid(json!({"maxItems": true}));
}

#[test]
fn unique_items_deep_equality() {
    let schema = json!({"type": "array", "uniqueItems": true});
    ok(schema.clone(), json!([]));
    ok(schema.clone(), json!([1, 2, 3]));
    ok(schema.clone(), json!([1, "1", true, null]));
    ok(schema.clone(), json!([{"a": 1}, {"a": 2}]));
    err(
        schema.clone(),
        json!([1, 2, 1]),
        "$",
        "array items must be unique (items at index 0 and 2 are equal)",
    );
    err(
        schema.clone(),
        json!(["a", "b", "c", "b"]),
        "$",
        "array items must be unique (items at index 1 and 3 are equal)",
    );
    err(
        schema.clone(),
        json!([{"a": 1}, {"a": 2}, {"a": 1}]),
        "$",
        "array items must be unique (items at index 0 and 2 are equal)",
    );
    err(
        schema.clone(),
        json!([[1], [2], [1]]),
        "$",
        "array items must be unique (items at index 0 and 2 are equal)",
    );
    err(
        schema.clone(),
        json!([null, null]),
        "$",
        "array items must be unique (items at index 0 and 1 are equal)",
    );
    ok(json!({"uniqueItems": false}), json!([1, 1]));
    ok(
        json!({"type": "object", "uniqueItems": true}),
        json!({"a": 1, "b": 1}),
    );
    assert_invalid(json!({"uniqueItems": "yes"}));
    assert_invalid(json!({"uniqueItems": 1}));
}

#[test]
fn items_schema_applies_to_all_elements() {
    let schema = json!({"type": "array", "items": {"type": "integer"}});
    ok(schema.clone(), json!([]));
    ok(schema.clone(), json!([1, 2, 3]));
    err(
        schema.clone(),
        json!([1, "x", 3]),
        "$[1]",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!(["a", "b"]),
        "$[0]",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!([true]),
        "$[0]",
        "is not of type \"integer\"",
    );
    // Keywords of the wrong instance type are ignored.
    ok(json!({"items": {"type": "integer"}}), json!("not an array"));
}

#[test]
fn nested_array_and_object_paths() {
    let schema = json!({
        "type": "array",
        "items": {
            "type": "object",
            "properties": {
                "a": {"type": "array", "items": {"type": "integer"}}
            }
        }
    });
    ok(schema.clone(), json!([{"a": [1, 2]}, {}]));
    err(
        schema.clone(),
        json!([{"a": [1, "x"]}]),
        "$[0].a[1]",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!([{"a": []}, {"a": ["bad"]}]),
        "$[1].a[0]",
        "is not of type \"integer\"",
    );
    err(
        schema,
        json!([{"a": 5}]),
        "$[0].a",
        "is not of type \"array\"",
    );
}

#[test]
fn prefix_items_and_items_schema() {
    let schema = json!({
        "type": "array",
        "prefixItems": [{"type": "string"}, {"type": "integer"}],
        "items": {"type": "boolean"}
    });
    ok(schema.clone(), json!([]));
    ok(schema.clone(), json!(["a"]));
    ok(schema.clone(), json!(["a", 1]));
    ok(schema.clone(), json!(["a", 1, true, false]));
    err(
        schema.clone(),
        json!([true]),
        "$[0]",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!(["a", "b"]),
        "$[1]",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!(["a", 1, "x"]),
        "$[2]",
        "is not of type \"boolean\"",
    );
    err(
        schema.clone(),
        json!(["a", 1, true, 1]),
        "$[3]",
        "is not of type \"boolean\"",
    );

    // Without items, extra elements are allowed.
    let open = json!({"prefixItems": [{"type": "string"}]});
    ok(open.clone(), json!(["a", 123, {"x": 1}]));
    err(open, json!([5]), "$[0]", "is not of type \"string\"");

    let empty_prefix = json!({"prefixItems": [], "items": {"type": "string"}});
    ok(empty_prefix.clone(), json!(["a", "b"]));
    err(
        empty_prefix,
        json!([1]),
        "$[0]",
        "is not of type \"string\"",
    );
}

#[test]
fn draft7_tuple_items_and_additional_items() {
    let schema = json!({
        "type": "array",
        "items": [{"type": "string"}, {"type": "number"}],
        "additionalItems": false
    });
    ok(schema.clone(), json!([]));
    ok(schema.clone(), json!(["a"]));
    ok(schema.clone(), json!(["a", 1]));
    ok(schema.clone(), json!(["a", 1.5]));
    err(
        schema.clone(),
        json!([1]),
        "$[0]",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!(["a", "b"]),
        "$[1]",
        "is not of type \"number\"",
    );
    err(
        schema.clone(),
        json!(["a", 1, true]),
        "$[2]",
        "schema is false",
    );
    err(
        schema.clone(),
        json!(["a", 1, "x", "y"]),
        "$[2]",
        "schema is false",
    );

    let typed_extra = json!({
        "items": [{"type": "string"}],
        "additionalItems": {"type": "integer"}
    });
    ok(typed_extra.clone(), json!(["a", 1, 2]));
    err(
        typed_extra.clone(),
        json!(["a", 1, "x"]),
        "$[2]",
        "is not of type \"integer\"",
    );
    err(
        typed_extra,
        json!(["a", 1, 2, 3.5]),
        "$[3]",
        "is not of type \"integer\"",
    );

    let open_tuple = json!({"items": [{"type": "string"}]});
    ok(open_tuple.clone(), json!(["a", {"any": true}, [1]]));
    err(open_tuple, json!([5]), "$[0]", "is not of type \"string\"");

    // additionalItems has no effect when items is a single schema.
    let ignored = json!({"items": {"type": "integer"}, "additionalItems": false});
    ok(ignored.clone(), json!([1, 2, 3]));
    err(
        ignored,
        json!([1, "x"]),
        "$[1]",
        "is not of type \"integer\"",
    );

    // additionalItems is validated for shape even when it has no effect.
    let invalid_extra = schema_err(json!({
        "items": {"type": "integer"},
        "additionalItems": 5
    }));
    assert!(matches!(invalid_extra, SchemaError::InvalidSchema(_)));
}

#[test]
fn additional_items_is_ignored_with_prefix_items_but_shape_is_checked() {
    let schema = json!({
        "prefixItems": [{"type": "string"}],
        "items": {"type": "integer"},
        "additionalItems": false
    });
    ok(schema.clone(), json!(["a", 1, 2]));
    err(
        schema,
        json!(["a", 1, "x"]),
        "$[2]",
        "is not of type \"integer\"",
    );

    // With prefixItems and no single-schema items, extra elements are allowed
    // and additionalItems does not reject them.
    let open = json!({
        "prefixItems": [{"type": "string"}],
        "additionalItems": false
    });
    ok(open.clone(), json!(["a", 1, {"x": 2}]));
    err(open, json!([5]), "$[0]", "is not of type \"string\"");

    // Shape validation still happens even when the keyword has no effect.
    let invalid = schema_err(json!({
        "prefixItems": [{"type": "string"}],
        "items": {"type": "string"},
        "additionalItems": 5
    }));
    assert!(matches!(invalid, SchemaError::InvalidSchema(_)));
}

#[test]
fn array_schema_keyword_errors() {
    assert_invalid(json!({"prefixItems": [{"type": "string"}], "items": [{"type": "integer"}]}));
    assert_invalid(json!({"items": 5}));
    assert_invalid(json!({"items": "string"}));
    assert_invalid(json!({"items": null}));
    assert_invalid(json!({"items": [5]}));
    assert_invalid(json!({"items": [{"type": "string"}], "additionalItems": 5}));
    assert_invalid(json!({"prefixItems": {}}));
    assert_invalid(json!({"prefixItems": "x"}));
    assert_invalid(json!({"prefixItems": [true, 5]}));
    assert_invalid(json!({"contains": 5}));
    assert_invalid(json!({"contains": "x"}));
    assert_invalid(json!({"minItems": "1"}));
    assert_invalid(json!({"uniqueItems": []}));
}

#[test]
fn contains_keyword() {
    let schema = json!({"type": "array", "contains": {"type": "integer"}});
    ok(schema.clone(), json!([1]));
    ok(schema.clone(), json!(["a", 1, true]));
    ok(schema.clone(), json!([1, 2, 3]));
    err(
        schema.clone(),
        json!([]),
        "$",
        "array does not contain any matching items",
    );
    err(
        schema.clone(),
        json!(["a", "b"]),
        "$",
        "array does not contain any matching items",
    );
    err(
        schema.clone(),
        json!([1.5, "x"]),
        "$",
        "array does not contain any matching items",
    );
    ok(
        json!({"contains": {"type": "integer"}}),
        json!("not an array"),
    );

    let structured = json!({"contains": {"type": "object", "required": ["id"]}});
    ok(structured.clone(), json!([{"name": "x"}, {"id": 1}]));
    ok(structured.clone(), json!([{"id": null}]));
    err(
        structured.clone(),
        json!([{"name": "x"}, {}]),
        "$",
        "array does not contain any matching items",
    );
    let typed = json!({"contains": {"type": "object", "required": ["id"], "properties": {"id": {"type": "integer"}}}});
    err(
        typed,
        json!([{"name": "x"}, {"id": null}]),
        "$",
        "array does not contain any matching items",
    );
}

#[test]
fn string_length_counts_unicode_scalars() {
    let schema = json!({"type": "string", "minLength": 2, "maxLength": 3});
    ok(schema.clone(), json!("ab"));
    ok(schema.clone(), json!("abc"));
    ok(schema.clone(), json!("éé"));
    ok(schema.clone(), json!("😀😀😀"));
    ok(schema.clone(), json!("aé😀"));
    err(
        schema.clone(),
        json!("a"),
        "$",
        "string is shorter than the minimum length of 2",
    );
    err(
        schema.clone(),
        json!("é"),
        "$",
        "string is shorter than the minimum length of 2",
    );
    err(
        schema.clone(),
        json!("abcd"),
        "$",
        "string is longer than the maximum length of 3",
    );
    err(
        schema.clone(),
        json!("😀😀😀😀"),
        "$",
        "string is longer than the maximum length of 3",
    );
    ok(json!({"minLength": 0}), json!(""));
    err(
        json!({"maxLength": 0}),
        json!("a"),
        "$",
        "string is longer than the maximum length of 0",
    );
    // Length keywords ignore non-strings.
    ok(json!({"minLength": 100}), json!([1]));
    ok(json!({"maxLength": 0}), json!({"a": "long string"}));
}

#[test]
fn string_pattern_is_unanchored_search() {
    let anchored = json!({"pattern": "^a.*z$"});
    ok(anchored.clone(), json!("az"));
    ok(anchored.clone(), json!("abcz"));
    err(
        anchored.clone(),
        json!("abc"),
        "$",
        "string does not match pattern \"^a.*z$\"",
    );
    err(
        anchored.clone(),
        json!(""),
        "$",
        "string does not match pattern \"^a.*z$\"",
    );
    err(
        anchored,
        json!("xazx"),
        "$",
        "string does not match pattern \"^a.*z$\"",
    );

    let search = json!({"pattern": "b"});
    ok(search.clone(), json!("abc"));
    ok(search.clone(), json!("b"));
    err(
        search.clone(),
        json!("ac"),
        "$",
        "string does not match pattern \"b\"",
    );
    ok(json!({"pattern": "^a"}), json!(123));
    ok(json!({"pattern": "[0-9]{2,}"}), json!("id-42"));
    err(
        json!({"pattern": "[0-9]{2,}"}),
        json!("id-4"),
        "$",
        "string does not match pattern \"[0-9]{2,}\"",
    );
}

#[test]
fn string_schema_keyword_errors() {
    let regex_error = schema_err(json!({"pattern": "("}));
    assert!(
        matches!(&regex_error, SchemaError::InvalidSchema(message) if message.contains("invalid regex")),
        "got {regex_error:?}"
    );
    assert_invalid(json!({"pattern": 5}));
    assert_invalid(json!({"pattern": true}));
    assert_invalid(json!({"minLength": -1}));
    assert_invalid(json!({"minLength": 1.5}));
    assert_invalid(json!({"minLength": "2"}));
    assert_invalid(json!({"maxLength": "3"}));
    assert_invalid(json!({"maxLength": true}));
    assert_invalid(json!({"maxLength": -2}));
}

#[test]
fn numeric_bounds_and_exclusivity() {
    let schema = json!({"type": "number", "minimum": 5, "maximum": 10});
    ok(schema.clone(), json!(5));
    ok(schema.clone(), json!(5.0));
    ok(schema.clone(), json!(7.5));
    ok(schema.clone(), json!(10));
    err(
        schema.clone(),
        json!(4.9),
        "$",
        "number is less than the minimum of 5",
    );
    err(
        schema.clone(),
        json!(10.1),
        "$",
        "number is greater than the maximum of 10",
    );
    err(
        schema,
        json!(-100),
        "$",
        "number is less than the minimum of 5",
    );

    let exclusive_minimum = json!({"type": "number", "exclusiveMinimum": 5});
    ok(exclusive_minimum.clone(), json!(5.1));
    err(
        exclusive_minimum.clone(),
        json!(5),
        "$",
        "number is less than or equal to the exclusive minimum of 5",
    );
    err(
        exclusive_minimum,
        json!(4),
        "$",
        "number is less than or equal to the exclusive minimum of 5",
    );

    let exclusive_maximum = json!({"type": "number", "exclusiveMaximum": 5});
    ok(exclusive_maximum.clone(), json!(4.9));
    err(
        exclusive_maximum.clone(),
        json!(5),
        "$",
        "number is greater than or equal to the exclusive maximum of 5",
    );
    err(
        exclusive_maximum,
        json!(6),
        "$",
        "number is greater than or equal to the exclusive maximum of 5",
    );

    let mixed = json!({"minimum": 4.5, "exclusiveMaximum": 10});
    ok(mixed.clone(), json!(4.5));
    ok(mixed.clone(), json!(9.99));
    err(
        mixed.clone(),
        json!(4),
        "$",
        "number is less than the minimum of 4.5",
    );
    err(
        mixed.clone(),
        json!(10),
        "$",
        "number is greater than or equal to the exclusive maximum of 10",
    );
    err(
        mixed,
        json!(11),
        "$",
        "number is greater than or equal to the exclusive maximum of 10",
    );

    let integers = json!({"minimum": 2, "maximum": 4});
    ok(integers.clone(), json!(2));
    ok(integers.clone(), json!(4));
    err(
        integers.clone(),
        json!(1),
        "$",
        "number is less than the minimum of 2",
    );
    err(
        integers,
        json!(5),
        "$",
        "number is greater than the maximum of 4",
    );
}

#[test]
fn multiple_of_tolerates_float_representation() {
    let threes = json!({"type": "number", "multipleOf": 3});
    ok(threes.clone(), json!(9));
    ok(threes.clone(), json!(0));
    ok(threes.clone(), json!(-6));
    ok(threes.clone(), json!(3.0));
    err(
        threes.clone(),
        json!(10),
        "$",
        "number is not a multiple of 3",
    );
    err(threes, json!(-7), "$", "number is not a multiple of 3");

    let tenths = json!({"multipleOf": 0.1});
    ok(tenths.clone(), json!(0.3));
    ok(tenths.clone(), json!(0.1));
    ok(tenths.clone(), json!(0.7));
    ok(tenths.clone(), json!(-0.3));
    err(
        tenths.clone(),
        json!(0.35),
        "$",
        "number is not a multiple of 0.1",
    );
    err(tenths, json!(1.25), "$", "number is not a multiple of 0.1");

    let halves = json!({"multipleOf": 0.5});
    ok(halves.clone(), json!(1.5));
    err(
        halves.clone(),
        json!(1.3),
        "$",
        "number is not a multiple of 0.5",
    );
    err(halves, json!(0.75), "$", "number is not a multiple of 0.5");

    let quarters = json!({"multipleOf": 2.5});
    ok(quarters.clone(), json!(7.5));
    err(
        quarters.clone(),
        json!(7),
        "$",
        "number is not a multiple of 2.5",
    );
    err(
        quarters.clone(),
        json!(-7.3),
        "$",
        "number is not a multiple of 2.5",
    );
    ok(quarters, json!(-7.5));

    let tolerance = json!({"multipleOf": 1});
    ok(tolerance.clone(), json!(1.0000000005));
    ok(tolerance.clone(), json!(1.0000000009));
    err(
        tolerance.clone(),
        json!(1.00001),
        "$",
        "number is not a multiple of 1",
    );
    err(
        tolerance,
        json!(1.0000000011),
        "$",
        "number is not a multiple of 1",
    );
}

#[test]
fn number_keyword_order_is_deterministic() {
    let schema = json!({
        "type": "number",
        "exclusiveMaximum": 30,
        "exclusiveMinimum": 20,
        "maximum": 5,
        "minimum": 10,
        "multipleOf": 3
    });
    err(
        schema.clone(),
        json!(8),
        "$",
        "number is not a multiple of 3",
    );
    err(
        schema.clone(),
        json!(9),
        "$",
        "number is less than the minimum of 10",
    );
    err(
        schema.clone(),
        json!(18),
        "$",
        "number is greater than the maximum of 5",
    );
    err(
        schema,
        json!(21),
        "$",
        "number is greater than the maximum of 5",
    );
    let only_exclusive = json!({"exclusiveMinimum": 20, "exclusiveMaximum": 30});
    err(
        only_exclusive.clone(),
        json!(20),
        "$",
        "number is less than or equal to the exclusive minimum of 20",
    );
    err(
        only_exclusive,
        json!(30),
        "$",
        "number is greater than or equal to the exclusive maximum of 30",
    );
}

#[test]
fn number_schema_keyword_errors() {
    assert_invalid(json!({"exclusiveMinimum": true}));
    assert_invalid(json!({"exclusiveMaximum": false}));
    assert_invalid(json!({"exclusiveMinimum": "5"}));
    assert_invalid(json!({"minimum": "5"}));
    assert_invalid(json!({"maximum": null}));
    assert_invalid(json!({"minimum": true}));
    assert_invalid(json!({"exclusiveMinimum": [5]}));
    assert_invalid(json!({"multipleOf": 0}));
    assert_invalid(json!({"multipleOf": -2}));
    assert_invalid(json!({"multipleOf": "2"}));
    assert_invalid(json!({"multipleOf": true}));
    assert_eq!(
        schema_err(json!({"multipleOf": 0})),
        SchemaError::InvalidSchema("`multipleOf` must be greater than 0".to_string())
    );
    assert_invalid(json!({"multipleOf": 0.0}));
}

#[test]
fn number_keywords_ignore_non_numbers() {
    let numeric = json!({"minimum": 5, "multipleOf": 2, "exclusiveMaximum": 1});
    ok(numeric.clone(), json!("abc"));
    ok(numeric.clone(), json!(true));
    ok(numeric.clone(), json!(null));
    ok(numeric.clone(), json!({"a": 1}));
    ok(numeric, json!([1]));

    let lengths = json!({"minLength": 3});
    ok(lengths.clone(), json!(5));
    ok(lengths, json!([1]));

    let min_items = json!({"minItems": 2});
    ok(min_items.clone(), json!({"a": 1}));
    ok(min_items, json!("xy"));

    let required = json!({"required": ["a"]});
    ok(required.clone(), json!([]));
    ok(required.clone(), json!("x"));
    ok(required, json!(5));
}

#[test]
fn all_of_propagates_first_failure() {
    let schema = json!({"allOf": [{"type": "object"}, {"required": ["a"]}]});
    ok(schema.clone(), json!({"a": 1}));
    err(
        schema.clone(),
        json!({}),
        "$",
        "missing required property 'a'",
    );
    err(schema.clone(), json!(5), "$", "is not of type \"object\"");
    ok(json!({"allOf": []}), json!("anything"));
    ok(json!({"allOf": [true, {"type": "integer"}]}), json!(5));
    err(
        json!({"allOf": [true, false]}),
        json!(5),
        "$",
        "schema is false",
    );
    let multi = json!({
        "allOf": [
            {"type": "object", "required": ["a"]},
            {"type": "object", "required": ["b"]}
        ]
    });
    ok(multi.clone(), json!({"a": 1, "b": 2}));
    err(multi, json!({"b": 2}), "$", "missing required property 'a'");
}

#[test]
fn any_of_matches_at_least_one() {
    let schema = json!({"anyOf": [{"type": "string"}, {"type": "integer"}]});
    ok(schema.clone(), json!("a"));
    ok(schema.clone(), json!(1));
    ok(schema.clone(), json!(1.0));
    err(
        schema.clone(),
        json!(true),
        "$",
        "value does not match any schema in anyOf",
    );
    err(
        schema.clone(),
        json!(null),
        "$",
        "value does not match any schema in anyOf",
    );
    err(
        schema.clone(),
        json!(1.5),
        "$",
        "value does not match any schema in anyOf",
    );
    err(
        json!({"anyOf": []}),
        json!(1),
        "$",
        "value does not match any schema in anyOf",
    );
    let objects = json!({
        "anyOf": [
            {"type": "object", "required": ["a"]},
            {"type": "object", "required": ["b"]}
        ]
    });
    ok(objects.clone(), json!({"b": 1}));
    err(
        objects,
        json!({"c": 1}),
        "$",
        "value does not match any schema in anyOf",
    );
}

#[test]
fn one_of_requires_exactly_one_match() {
    let schema = json!({
        "oneOf": [
            {"type": "integer"},
            {"type": "number", "minimum": 0}
        ]
    });
    ok(schema.clone(), json!(-5));
    ok(schema.clone(), json!(5.5));
    err(
        schema.clone(),
        json!(5),
        "$",
        "value matches more than one schema in oneOf (2 matches)",
    );
    err(
        schema.clone(),
        json!(0),
        "$",
        "value matches more than one schema in oneOf (2 matches)",
    );
    err(
        schema.clone(),
        json!("x"),
        "$",
        "value does not match any schema in oneOf",
    );
    err(
        schema.clone(),
        json!(true),
        "$",
        "value does not match any schema in oneOf",
    );
    err(
        json!({"oneOf": []}),
        json!(1),
        "$",
        "value does not match any schema in oneOf",
    );
    let typed = json!({
        "oneOf": [
            {"type": "number"},
            {"type": "integer"},
            {"type": "string"}
        ]
    });
    ok(typed.clone(), json!(5.5));
    ok(typed.clone(), json!("5"));
    err(
        typed.clone(),
        json!(5),
        "$",
        "value matches more than one schema in oneOf (2 matches)",
    );
    err(
        typed,
        json!(true),
        "$",
        "value does not match any schema in oneOf",
    );
}

#[test]
fn not_inverts_a_schema() {
    let schema = json!({"not": {"type": "string"}});
    ok(schema.clone(), json!(1));
    ok(schema.clone(), json!(null));
    ok(schema.clone(), json!({"a": 1}));
    err(
        schema.clone(),
        json!("x"),
        "$",
        "value must not match the schema in not",
    );
    err(
        json!({"not": true}),
        json!(1),
        "$",
        "value must not match the schema in not",
    );
    ok(json!({"not": false}), json!(1));
    let nested = json!({"not": {"properties": {"a": {"type": "integer"}}, "required": ["a"]}});
    ok(nested.clone(), json!({}));
    err(
        nested,
        json!({"a": 1}),
        "$",
        "value must not match the schema in not",
    );
}

#[test]
fn if_then_else() {
    let schema = json!({
        "if": {"properties": {"kind": {"const": "a"}}, "required": ["kind"]},
        "then": {"required": ["a"]},
        "else": {"required": ["b"]}
    });
    ok(schema.clone(), json!({"kind": "a", "a": 1}));
    ok(schema.clone(), json!({"kind": "b", "b": 2}));
    ok(schema.clone(), json!({"kind": "c", "b": 1}));
    err(
        schema.clone(),
        json!({"kind": "a"}),
        "$",
        "missing required property 'a'",
    );
    err(
        schema.clone(),
        json!({"kind": "b"}),
        "$",
        "missing required property 'b'",
    );
    err(
        schema.clone(),
        json!({}),
        "$",
        "missing required property 'b'",
    );

    let conditional_only = json!({"if": {"type": "string"}});
    ok(conditional_only.clone(), json!(5));
    ok(conditional_only.clone(), json!("x"));

    let dangling = json!({"then": {"required": ["x"]}, "else": {"required": ["y"]}});
    ok(dangling.clone(), json!({}));
    ok(dangling, json!("anything"));

    let only_then = json!({"if": {"type": "string"}, "then": {"minLength": 2}});
    ok(only_then.clone(), json!("ab"));
    ok(only_then.clone(), json!(5));
    err(
        only_then.clone(),
        json!("a"),
        "$",
        "string is shorter than the minimum length of 2",
    );

    let only_else = json!({"if": {"type": "string"}, "else": {"type": "integer"}});
    ok(only_else.clone(), json!("x"));
    ok(only_else.clone(), json!(5));
    err(only_else, json!(5.5), "$", "is not of type \"integer\"");
}

#[test]
fn combinator_schema_errors() {
    assert_invalid(json!({"allOf": {}}));
    assert_invalid(json!({"allOf": "x"}));
    assert_invalid(json!({"allOf": [1]}));
    assert_invalid(json!({"anyOf": {"type": "string"}}));
    assert_invalid(json!({"anyOf": [true, 5]}));
    assert_invalid(json!({"oneOf": {"a": 1}}));
    assert_invalid(json!({"oneOf": [{"type": "string"}, []]}));
    assert_invalid(json!({"not": []}));
    assert_invalid(json!({"not": "x"}));
    assert_invalid(json!({"if": 1}));
    assert_invalid(json!({"then": "x"}));
    assert_invalid(json!({"else": 3}));
}

#[test]
fn local_ref_to_defs_and_definitions() {
    let schema = json!({
        "$defs": {"positive": {"type": "integer", "minimum": 1}},
        "type": "object",
        "properties": {"n": {"$ref": "#/$defs/positive"}}
    });
    ok(schema.clone(), json!({"n": 2}));
    ok(schema.clone(), json!({}));
    err(
        schema.clone(),
        json!({"n": 0}),
        "$.n",
        "number is less than the minimum of 1",
    );
    err(
        schema.clone(),
        json!({"n": "x"}),
        "$.n",
        "is not of type \"integer\"",
    );

    let legacy = json!({
        "definitions": {"name": {"type": "string", "minLength": 1}},
        "type": "object",
        "properties": {"name": {"$ref": "#/definitions/name"}}
    });
    ok(legacy.clone(), json!({"name": "Ada"}));
    err(
        legacy.clone(),
        json!({"name": ""}),
        "$.name",
        "string is shorter than the minimum length of 1",
    );
    err(
        legacy.clone(),
        json!({"name": 5}),
        "$.name",
        "is not of type \"string\"",
    );

    let root_ref = json!({
        "definitions": {
            "person": {
                "type": "object",
                "required": ["name"],
                "properties": {"name": {"type": "string"}}
            }
        },
        "$ref": "#/definitions/person"
    });
    ok(root_ref.clone(), json!({"name": "Ada"}));
    err(
        root_ref.clone(),
        json!({"name": 5}),
        "$.name",
        "is not of type \"string\"",
    );
    err(root_ref, json!({}), "$", "missing required property 'name'");
}

#[test]
fn local_ref_escaped_pointer_tokens() {
    let schema = json!({
        "$defs": {"a/b~c": {"type": "integer", "minimum": 10}},
        "$ref": "#/$defs/a~1b~0c"
    });
    ok(schema.clone(), json!(12));
    err(
        schema.clone(),
        json!(5),
        "$",
        "number is less than the minimum of 10",
    );
    err(
        schema.clone(),
        json!("x"),
        "$",
        "is not of type \"integer\"",
    );

    let spaced = json!({
        "$defs": {"with space": {"type": "string"}},
        "type": "object",
        "properties": {"v": {"$ref": "#/$defs/with space"}}
    });
    ok(spaced.clone(), json!({"v": "ok"}));
    err(spaced, json!({"v": 1}), "$.v", "is not of type \"string\"");

    let tilde_one = json!({
        "$defs": {"~1": {"type": "boolean"}},
        "$ref": "#/$defs/~01"
    });
    ok(tilde_one.clone(), json!(true));
    err(tilde_one, json!(1), "$", "is not of type \"boolean\"");
}

#[test]
fn self_referencing_ref_to_root() {
    let schema = json!({
        "type": "object",
        "properties": {"value": {"type": "integer"}, "child": {"$ref": "#"}}
    });
    ok(schema.clone(), json!({}));
    ok(schema.clone(), json!({"child": {}}));
    ok(schema.clone(), json!({"child": {"child": {"value": 1}}}));
    err(
        schema.clone(),
        json!({"child": 5}),
        "$.child",
        "is not of type \"object\"",
    );
    err(
        schema.clone(),
        json!({"child": {"value": "x"}}),
        "$.child.value",
        "is not of type \"integer\"",
    );
    err(schema.clone(), json!([1]), "$", "is not of type \"object\"");
    err(
        schema,
        json!({"child": {"child": {"child": {"value": "deep"}}}}),
        "$.child.child.child.value",
        "is not of type \"integer\"",
    );
}

#[test]
fn ref_ignores_sibling_keywords() {
    let schema = json!({
        "$defs": {"s": {"type": "string"}},
        "$ref": "#/$defs/s",
        "type": "integer",
        "minLength": 100
    });
    ok(schema.clone(), json!("ok"));
    ok(schema.clone(), json!("x"));
    err(schema.clone(), json!(5), "$", "is not of type \"string\"");

    let ignored_shape = json!({
        "$defs": {"s": {"type": "string", "minLength": 2}},
        "$ref": "#/$defs/s",
        "pattern": "(",
        "required": "not-an-array"
    });
    ok(ignored_shape.clone(), json!("ab"));
    err(
        ignored_shape,
        json!("a"),
        "$",
        "string is shorter than the minimum length of 2",
    );

    let nested = json!({
        "$defs": {"s": {"type": "integer"}},
        "type": "object",
        "properties": {"x": {"$ref": "#/$defs/s", "minimum": 100}}
    });
    ok(nested.clone(), json!({"x": 1}));
    err(
        nested,
        json!({"x": "no"}),
        "$.x",
        "is not of type \"integer\"",
    );
}

#[test]
fn ref_chains_and_forward_pointer_targets() {
    let chain = json!({
        "$defs": {
            "a": {"$ref": "#/$defs/b"},
            "b": {"type": "string"}
        },
        "$ref": "#/$defs/a"
    });
    ok(chain.clone(), json!("hi"));
    err(chain, json!(1), "$", "is not of type \"string\"");

    let forward = json!({
        "type": "object",
        "properties": {
            "a": {"$ref": "#/properties/holder/allOf/1"},
            "holder": {"allOf": [{"type": "number"}, {"type": "integer"}]}
        }
    });
    ok(forward.clone(), json!({"a": 5}));
    ok(forward.clone(), json!({"a": 5, "holder": 3}));
    err(
        forward.clone(),
        json!({"a": "x"}),
        "$.a",
        "is not of type \"integer\"",
    );
    err(
        forward,
        json!({"a": 5, "holder": "s"}),
        "$.holder",
        "is not of type \"number\"",
    );
}

#[test]
fn unknown_and_invalid_refs() {
    assert_eq!(
        schema_err(json!({"$ref": "#/$defs/missing"})),
        SchemaError::UnknownRef("#/$defs/missing".to_string())
    );
    assert_eq!(
        schema_err(json!({"$ref": "https://example.com/schema.json"})),
        SchemaError::UnknownRef("https://example.com/schema.json".to_string())
    );
    assert_eq!(
        schema_err(json!({"$ref": "#anchor"})),
        SchemaError::UnknownRef("#anchor".to_string())
    );
    assert_eq!(
        schema_err(json!({"$ref": "#/"})),
        SchemaError::UnknownRef("#/".to_string())
    );
    assert_eq!(
        schema_err(json!({
            "$defs": {"thing": {"type": "string"}},
            "$ref": "#/$defs/thing/properties/x"
        })),
        SchemaError::UnknownRef("#/$defs/thing/properties/x".to_string())
    );
    assert_eq!(
        schema_err(json!({"$ref": "not-a-ref"})),
        SchemaError::UnknownRef("not-a-ref".to_string())
    );
    assert_eq!(
        schema_err(json!({"$ref": 5})),
        SchemaError::InvalidSchema("`$ref` must be a string".to_string())
    );
    let target = schema_err(json!({"$defs": {"x": 5}, "$ref": "#/$defs/x"}));
    assert!(
        matches!(&target, SchemaError::InvalidSchema(message) if message.contains("must be an object or boolean")),
        "got {target:?}"
    );
    assert_eq!(
        schema_err(json!({"properties": {"a": {"$ref": "#/$defs/nope"}}})),
        SchemaError::UnknownRef("#/$defs/nope".to_string())
    );
    assert_eq!(
        schema_err(json!({
            "allOf": [{"type": "string"}],
            "properties": {"a": {"$ref": "#/allOf/9"}}
        })),
        SchemaError::UnknownRef("#/allOf/9".to_string())
    );
}

#[test]
fn definitions_are_compiled_eagerly() {
    let bad_regex = schema_err(json!({"type": "string", "$defs": {"bad": {"pattern": "("}}}));
    assert!(
        matches!(bad_regex, SchemaError::InvalidSchema(message) if message.contains("invalid regex"))
    );
    assert_invalid(json!({"$defs": []}));
    assert_invalid(json!({"$defs": {"x": 5}}));
    assert_invalid(json!({"definitions": "nope"}));
    assert_invalid(json!({"definitions": {"bad": {"type": "nope"}}}));
    ok(
        json!({"definitions": {"ok": {"type": "integer"}}}),
        json!("anything"),
    );
    ok(
        json!({"$defs": {"a": {"$ref": "#/$defs/a"}}}),
        json!("a cyclic definition that is never referenced is fine"),
    );
}

#[test]
fn recursion_limit_on_cyclic_refs() {
    let direct = json!({"$ref": "#"});
    let failure = err(direct, json!(1), "$", "recursion limit exceeded");
    assert_eq!(failure.to_string(), "$: recursion limit exceeded");

    let self_def = json!({
        "$defs": {"a": {"$ref": "#/$defs/a"}},
        "$ref": "#/$defs/a"
    });
    err(self_def, json!("x"), "$", "recursion limit exceeded");

    let mutual = json!({
        "$defs": {
            "a": {"$ref": "#/$defs/b"},
            "b": {"$ref": "#/$defs/a"}
        },
        "$ref": "#/$defs/a"
    });
    err(mutual, json!(null), "$", "recursion limit exceeded");
}

#[test]
fn recursive_schema_consumes_bounded_data() {
    let schema = json!({
        "$defs": {
            "node": {
                "type": "object",
                "properties": {
                    "value": {"type": "integer"},
                    "next": {"$ref": "#/$defs/node"}
                }
            }
        },
        "$ref": "#/$defs/node"
    });
    ok(schema.clone(), json!({"value": 1}));
    ok(
        schema.clone(),
        json!({"value": 1, "next": {"value": 2, "next": {"value": 3}}}),
    );
    err(
        schema.clone(),
        json!({"next": {"next": {"value": "bad"}}}),
        "$.next.next.value",
        "is not of type \"integer\"",
    );
    err(
        schema.clone(),
        json!({"next": 5}),
        "$.next",
        "is not of type \"object\"",
    );

    // 60 objects is below the 64-expansion limit.
    let mut shallow = json!({"value": 1});
    for _ in 0..59 {
        shallow = json!({"next": shallow});
    }
    ok(schema.clone(), shallow);

    // 71 objects crosses the limit: the 64th `next` reference fails.
    let mut deep = json!({"value": 1});
    for _ in 0..70 {
        deep = json!({"next": deep});
    }
    let expected_path = format!("${}", ".next".repeat(64));
    err(schema, deep, &expected_path, "recursion limit exceeded");
}

#[test]
fn compile_depth_limit_returns_recursion_limit_variant() {
    let mut schema = json!({"type": "string"});
    for _ in 0..300 {
        schema = json!({"not": schema});
    }
    let error = Schema::compile(&schema).expect_err("300 nested `not` schemas exceed the limit");
    assert_eq!(error, SchemaError::RecursionLimit);

    let mut shallow = json!({"type": "string"});
    for _ in 0..10 {
        shallow = json!({"not": shallow});
    }
    assert!(Schema::compile(&shallow).is_ok());

    // Two negations behave like the inner schema.
    let double_not = json!({"not": {"not": {"type": "string"}}});
    ok(double_not.clone(), json!("x"));
    err(
        double_not,
        json!(5),
        "$",
        "value must not match the schema in not",
    );
}

#[test]
fn format_and_annotation_keywords_are_ignored() {
    let email = json!({"type": "string", "format": "email"});
    ok(email.clone(), json!("definitely not an email"));
    ok(email.clone(), json!(""));
    ok(json!({"format": "uuid"}), json!(123));
    ok(json!({"format": 5}), json!(null));
    ok(json!({"format": "date-time"}), json!({"not": "a date"}));

    let annotated = json!({
        "title": 5,
        "description": [],
        "default": {"anything": true},
        "$schema": 7,
        "$id": "not a uri",
        "$comment": {},
        "examples": "not an array",
        "x-custom": {"any": "value"},
        "type": "integer",
        "format": "int64"
    });
    ok(annotated.clone(), json!(7));
    err(annotated, json!("7"), "$", "is not of type \"integer\"");

    let unsupported = json!({
        "dependentRequired": {"a": 5},
        "dependentSchemas": {"a": 5},
        "minContains": "x",
        "maxContains": "x",
        "unevaluatedProperties": 7,
        "unevaluatedItems": 7,
        "contentEncoding": 7
    });
    ok(unsupported, json!({"a": 1, "b": 2}));
}

#[test]
fn free_validate_function() {
    assert_eq!(validate(&json!({"type": "string"}), &json!("x")), Ok(()));
    assert_eq!(validate(&json!({"type": "integer"}), &json!(1.0)), Ok(()));

    let failure = validate(&json!({"type": "integer"}), &json!("x")).unwrap_err();
    assert_eq!(failure.path, "$");
    assert_eq!(failure.message, "is not of type \"integer\"");

    let bad_schema = validate(&json!(5), &json!(1)).unwrap_err();
    assert_eq!(bad_schema.path, "$");
    assert!(bad_schema.message.starts_with("invalid schema:"));

    let unknown_ref = validate(&json!({"$ref": "#/$defs/missing"}), &json!(1)).unwrap_err();
    assert_eq!(unknown_ref.path, "$");
    assert!(unknown_ref.message.contains("invalid schema:"));
    assert!(unknown_ref
        .message
        .contains("unknown $ref: #/$defs/missing"));

    let nested = validate(
        &json!({"properties": {"a": {"type": "string"}}}),
        &json!({"a": 1}),
    )
    .unwrap_err();
    assert_eq!(
        nested,
        ValidationFailure {
            path: "$.a".to_string(),
            message: "is not of type \"string\"".to_string()
        }
    );
    assert_eq!(nested.to_string(), "$.a: is not of type \"string\"");
}

#[test]
fn failure_display_and_error_traits() {
    let failure = ValidationFailure {
        path: "$.a[0]".to_string(),
        message: "boom".to_string(),
    };
    assert_eq!(failure.to_string(), "$.a[0]: boom");
    let copy = failure.clone();
    assert_eq!(copy, failure);
    assert_error::<ValidationFailure>();

    let actual = err(
        json!({"properties": {"name": {"type": "integer"}}}),
        json!({"name": "x"}),
        "$.name",
        "is not of type \"integer\"",
    );
    assert_eq!(actual.to_string(), "$.name: is not of type \"integer\"");

    let root = err(json!(false), json!(0), "$", "schema is false");
    assert_eq!(root.to_string(), "$: schema is false");
}

#[test]
fn schema_error_display_and_traits() {
    assert_error::<SchemaError>();
    let invalid = SchemaError::InvalidSchema("bad keyword".to_string());
    assert_eq!(invalid.to_string(), "invalid schema: bad keyword");
    let unknown = SchemaError::UnknownRef("#/$defs/x".to_string());
    assert_eq!(unknown.to_string(), "unknown $ref: #/$defs/x");
    let limit = SchemaError::RecursionLimit;
    assert_eq!(
        limit.to_string(),
        "schema nesting exceeds the compile depth limit of 128 levels"
    );
    assert_eq!(limit.clone(), limit);
    assert_ne!(invalid, unknown);
    let errors = [invalid, unknown, limit];
    assert_eq!(errors.len(), 3);
}

#[test]
fn error_path_examples_from_contract() {
    // "$.users[2].email" style path through nested arrays and objects.
    let schema = json!({
        "type": "object",
        "properties": {
            "users": {
                "type": "array",
                "items": {
                    "type": "object",
                    "required": ["email"],
                    "properties": {"email": {"type": "string", "format": "email"}}
                }
            }
        }
    });
    ok(
        schema.clone(),
        json!({"users": [{"email": "a@b.c"}, {"email": "d@e.f"}]}),
    );
    err(
        schema.clone(),
        json!({"users": [{"email": "a@b.c"}, {"email": "d@e.f"}, {"email": 42}]}),
        "$.users[2].email",
        "is not of type \"string\"",
    );
    err(
        schema.clone(),
        json!({"users": [{"email": "a@b.c"}, {"email": "d@e.f"}, {}]}),
        "$.users[2]",
        "missing required property 'email'",
    );
    err(
        schema.clone(),
        json!({"users": "nope"}),
        "$.users",
        "is not of type \"array\"",
    );
    err(
        schema,
        json!({"users": [{"email": "a@b.c"}, {"email": "d@e.f"}, {"email": "x@y.z"}, {"email": "z@y.x"}, "not an object"]}),
        "$.users[4]",
        "is not of type \"object\"",
    );
}
