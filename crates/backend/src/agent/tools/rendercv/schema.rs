use serde_json::Value;
use std::sync::LazyLock;
// LSP:
// # yaml-language-server: $schema=https://raw.githubusercontent.com/rendercv/rendercv/refs/tags/v2.8/schema.json
use anyhow::Result;
use jsonschema::validate;

const SCHEMA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("schema.json")).expect("Failed to parse JSON schema")
});

pub type ValidationResult<'a> = Result<(), jsonschema::ValidationError<'a>>;

pub fn validate_cv_yaml<'a>(data: &'a serde_json::Value) -> ValidationResult<'a> {
    validate(&SCHEMA, data)
}
