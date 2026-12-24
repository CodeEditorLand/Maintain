//! # Codegen::Output::Transport::TypeScript::Value::Shape: the typed object of one shape reference
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> Value`: the typed object of one shape reference.

use Common::Transport::Manifest::Entry::Entry;

/// The typed object of one shape reference.
pub fn Fn(Row:&Entry) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("Name"), Value::String(Row.Shape.Name.clone())),
		(String::from("SchemaId"), Value::String(Row.Shape.SchemaId.clone())),
		(
			String::from("Source"),
			Value::String(format!("{:?}", Row.Shape.Source)),
		),
	])
}
