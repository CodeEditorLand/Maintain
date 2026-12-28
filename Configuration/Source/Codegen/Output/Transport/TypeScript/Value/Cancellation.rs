//! # Codegen::Output::Transport::TypeScript::Value::Cancellation: the typed object of one cancellation policy
//!
//! ## Contract
//!
//! - `Fn() -> Value`: the typed object of one cancellation policy.

/// The typed object of one cancellation policy.
pub fn Fn() -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(vec![
		(String::from("Supported"), Value::Bool(false)),

		(String::from("Method"), Value::String(String::new())),
	])
}
