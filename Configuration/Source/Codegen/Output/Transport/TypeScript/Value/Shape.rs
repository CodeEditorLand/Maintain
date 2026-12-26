//! # Codegen::Output::Transport::TypeScript::Value::Shape: the typed object of one shape reference
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> Value`: the typed object of one shape reference.

/// The typed object of one shape reference.
pub fn Fn(Row:&Entry) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(vec![
		(String::from("Name"), Value::String(Row.Shape.Name.clone())),

		(String::from("SchemaId"), Value::String(Row.Shape.SchemaID.clone())),

		(
			String::from("Source"),

			Value::String(format!("{:?}", Row.Shape.Source)),
		),
	])
}

use Common::Transport::Manifest::Entry::Entry;
