//! # Test::TypeScript::Support::Row: A one-property object row.

/// A one-property object row.
pub(crate) fn Fn(Key: &str, Text: &str) -> Value {
	Value::Object(vec![(Key.to_string(), Value::String(Text.to_string()))])
}

use Syntactic::TypeScript::Model::Value::ModelValueEnum as Value;
