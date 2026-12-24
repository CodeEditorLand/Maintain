//! # Codegen::Output::Transport::TypeScript::Value::Names: the typed string array of one name list
//!
//! ## Contract
//!
//! - `Fn(Names:&[String]) -> Value`: the typed string array of one name list.

/// The typed string array of one name list.
pub fn Fn(Names:&[String]) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Array(Names.iter().map(|Each| Value::String(Each.clone())).collect())
}
