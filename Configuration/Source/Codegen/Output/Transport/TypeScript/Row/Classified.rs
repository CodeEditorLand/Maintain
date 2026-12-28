//! # Codegen::Output::Transport::TypeScript::Row::Classified: the typed object of one classified row
//!
//! ## Contract
//!
//! - `Fn(Row:&Project::Classified) -> Value`: the typed object of one
//!   classified row.

/// The typed object of one classified row.
pub fn Fn(
	Row:&Project::Classified::Struct,
) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(vec![
		(String::from("Source"), Value::String(Row.Source.clone())),

		(String::from("ID"), Value::String(Row.ID.clone())),

		(String::from("Reason"), Value::String(Row.Reason.clone())),
	])
}

use crate::Derive::Transport::Project;
