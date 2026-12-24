//! # Codegen::Output::Transport::TypeScript::Value::Proxy: the typed object of one proxy reference
//!
//! ## Contract
//!
//! - `Fn(Row:&ProxyRef) -> Value`: the typed object of one proxy reference.

/// The typed object of one proxy reference.
pub fn Fn(
	Row:&Common::Transport::Manifest::Entry::ProxyRef,
) -> Syntactic::TypeScript::Model::Value {
	use Syntactic::TypeScript::Model::Value;

	Value::Object(vec![
		(String::from("ID"), Value::String(Row.ID.clone())),
		(String::from("Interface"), Value::String(Row.Interface.clone())),
	])
}
