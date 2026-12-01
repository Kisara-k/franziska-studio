//! Arguments of a tool call, checked against the schema the model was given before the
//! operation runs. A value of the wrong plain type that can only mean one thing ("5" for
//! 5) is converted; anything else is answered with one message naming every field, so
//! the model can correct the call in one step. The operation's own parsing stays the
//! authority on what it accepts: this only covers what the schema states (required
//! fields, types, enumerations), and ignores fields the schema does not mention.

use serde_json::Value;

/// Converts what can be converted, then reports everything that still does not fit.
pub fn check(schema: &Value, args: &mut Value) -> Result<(), String> {
    coerce(schema, args);
    let mut problems = Vec::new();
    validate(schema, args, "", &mut problems);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "The arguments do not fit this tool: {}. Correct them and call it again.",
            problems.join("; ")
        ))
    }
}

/// The types a schema allows: `"type"` is one name or a list of names.
fn types(schema: &Value) -> Vec<&str> {
    match &schema["type"] {
        Value::String(one) => vec![one.as_str()],
        Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

fn fits(value: &Value, kind: &str) -> bool {
    match kind {
        "string" => value.is_string(),
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "boolean" => value.is_boolean(),
        "array" => value.is_array(),
        "object" => value.is_object(),
        "null" => value.is_null(),
        _ => true,
    }
}

fn coerce(schema: &Value, value: &mut Value) {
    let wanted = types(schema);
    if !wanted.is_empty() && !wanted.iter().any(|kind| fits(value, kind)) {
        let converted = wanted.iter().find_map(|kind| convert(value, kind));
        if let Some(converted) = converted {
            *value = converted;
        }
    }
    match value {
        Value::Object(map) => {
            if let Some(properties) = schema["properties"].as_object() {
                for (name, property) in properties {
                    if let Some(inner) = map.get_mut(name) {
                        coerce(property, inner);
                    }
                }
            }
        }
        Value::Array(items) if schema["items"].is_object() => {
            for item in items {
                coerce(&schema["items"], item);
            }
        }
        _ => {}
    }
}

/// A scalar written as another scalar, where the meaning is not in doubt.
fn convert(value: &Value, kind: &str) -> Option<Value> {
    match (kind, value) {
        ("string", Value::Number(n)) => Some(Value::String(n.to_string())),
        ("string", Value::Bool(b)) => Some(Value::String(b.to_string())),
        ("integer", Value::String(s)) => s.trim().parse::<i64>().ok().map(Value::from),
        ("integer", Value::Number(n)) => n
            .as_f64()
            .filter(|f| f.fract() == 0.0 && f.abs() < 9e15)
            .map(|f| Value::from(f as i64)),
        ("number", Value::String(s)) => s
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|f| f.is_finite())
            .and_then(|f| serde_json::Number::from_f64(f).map(Value::Number)),
        ("boolean", Value::String(s)) => match s.trim().to_lowercase().as_str() {
            "true" => Some(Value::Bool(true)),
            "false" => Some(Value::Bool(false)),
            _ => None,
        },
        _ => None,
    }
}

fn describe(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

fn validate(schema: &Value, value: &Value, path: &str, problems: &mut Vec<String>) {
    let name = if path.is_empty() {
        "the arguments"
    } else {
        path
    };
    let wanted = types(schema);
    if !wanted.is_empty() && !wanted.iter().any(|kind| fits(value, kind)) {
        problems.push(format!(
            "{name} must be {}, not {}",
            wanted.join(" or "),
            describe(value)
        ));
        return;
    }
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(value)
    {
        let list: Vec<String> = allowed.iter().map(Value::to_string).collect();
        problems.push(format!("{name} must be one of {}", list.join(", ")));
    }
    match value {
        Value::Object(map) => {
            for required in schema["required"].as_array().into_iter().flatten() {
                let Some(field) = required.as_str() else {
                    continue;
                };
                if map.get(field).is_none_or(Value::is_null) {
                    problems.push(format!("{} is required", join(path, field)));
                }
            }
            if let Some(properties) = schema["properties"].as_object() {
                for (field, property) in properties {
                    // An optional field sent as null is the same as leaving it out.
                    if let Some(inner) = map.get(field).filter(|v| !v.is_null()) {
                        validate(property, inner, &join(path, field), problems);
                    }
                }
            }
        }
        Value::Array(items) if schema["items"].is_object() => {
            for (index, item) in items.iter().enumerate() {
                validate(
                    &schema["items"],
                    item,
                    &format!("{name}[{index}]"),
                    problems,
                );
            }
        }
        _ => {}
    }
}

fn join(path: &str, field: &str) -> String {
    if path.is_empty() {
        field.to_string()
    } else {
        format!("{path}.{field}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn schema() -> Value {
        json!({
            "type": "object",
            "properties": {
                "title": { "type": "string" },
                "minutes": { "type": "integer" },
                "share": { "type": "number" },
                "done": { "type": "boolean" },
                "status": { "type": "string", "enum": ["open", "done"] },
                "steps": { "type": "array", "items": {
                    "type": "object",
                    "properties": { "title": { "type": "string" }, "minutes": { "type": "integer" } },
                    "required": ["title"]
                } }
            },
            "required": ["title"]
        })
    }

    #[test]
    fn fitting_arguments_pass_unchanged() {
        let mut args = json!({ "title": "Write", "minutes": 25, "done": false, "status": "open" });
        let before = args.clone();
        assert_eq!(check(&schema(), &mut args), Ok(()));
        assert_eq!(args, before);
    }

    #[test]
    fn a_scalar_written_as_another_is_converted() {
        let mut args = json!({
            "title": 7, "minutes": "25", "share": "0.5", "done": "True",
            "steps": [{ "title": "One", "minutes": 10.0 }]
        });
        assert_eq!(check(&schema(), &mut args), Ok(()));
        assert_eq!(
            args,
            json!({
                "title": "7", "minutes": 25, "share": 0.5, "done": true,
                "steps": [{ "title": "One", "minutes": 10 }]
            })
        );
    }

    #[test]
    fn every_problem_is_named_in_one_message() {
        let mut args = json!({ "minutes": "soon", "status": "later", "steps": [{ "minutes": 5 }] });
        let message = check(&schema(), &mut args).unwrap_err();
        assert!(message.contains("title is required"), "{message}");
        assert!(
            message.contains("minutes must be integer, not a string"),
            "{message}"
        );
        assert!(
            message.contains("status must be one of \"open\", \"done\""),
            "{message}"
        );
        assert!(message.contains("steps[0].title is required"), "{message}");
    }

    #[test]
    fn null_is_absent_for_an_optional_field_and_missing_for_a_required_one() {
        let mut optional = json!({ "title": "Write", "minutes": null });
        assert_eq!(check(&schema(), &mut optional), Ok(()));
        let mut required = json!({ "title": null });
        assert!(
            check(&schema(), &mut required)
                .unwrap_err()
                .contains("title is required")
        );
    }

    #[test]
    fn arguments_that_are_not_an_object_are_refused() {
        let mut args = json!(["Write"]);
        let message = check(&schema(), &mut args).unwrap_err();
        assert!(
            message.contains("the arguments must be object, not an array"),
            "{message}"
        );
    }

    #[test]
    fn what_the_schema_does_not_state_is_left_to_the_operation() {
        let mut args = json!({ "title": "Write", "colour": 3 });
        assert_eq!(check(&schema(), &mut args), Ok(()));
        let mut free = json!({ "anything": [1, "two"] });
        assert_eq!(check(&json!({}), &mut free), Ok(()));
    }
}
