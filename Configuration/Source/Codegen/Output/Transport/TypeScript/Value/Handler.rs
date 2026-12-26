//! # Codegen::Output::Transport::TypeScript::Value::Handler: the typed object of one handler reference
//!
//! ## Contract
//!
//! - `Fn(Row:&HandlerRef) -> Value`: the typed object of one handler reference.

/// The typed object of one handler reference.
pub fn Fn(
	Row:&Common::Transport::Manifest::Entry::HandlerRef,
) -> Syntactic::TypeScript::Model::Value::Enum {

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(vec![
		(String::from("Wire"), Value::String(Row.Wire.clone())),

		(String::from("Module"), Value::String(Row.Module.clone())),

		(String::from("Function"), Value::String(Row.Function.clone())),
	])
}
