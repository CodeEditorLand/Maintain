//! # Codegen::Output::Transport::TypeScript::Row::Channel: the typed object of one channel row
//!
//! ## Contract
//!
//! - `Fn(Row:&Channel) -> Value`: the typed object of one channel row.

/// The typed object of one channel row.
pub fn Fn(Row:&Channel) -> Syntactic::TypeScript::Model::Value::Enum {

	let mut Members:Vec<(String, Value)> = vec![
		(String::from("ID"), Value::String(Row.ID.AsStr().to_string())),

		(String::from("Wire"), Value::String(Row.Wire.AsStr().to_string())),

		(String::from("NumericId"), Value::Number(f64::from(Row.NumericID))),

		(String::from("Kind"), Value::String(format!("{:?}", Row.Kind))),
	];

	if !Row.Methods.is_empty() {
		Members.push((
			String::from("Methods"),

			super::super::Value::Names::Fn(&Row.Methods),
		));
	}

	if !Row.Events.is_empty() {
		Members.push((
			String::from("Events"),

			super::super::Value::Names::Fn(&Row.Events),
		));
	}

	if let Some(Proxy) = &Row.Proxy {
		Members.push((
			String::from("Proxy"),

			super::super::Value::Proxy::Fn(Proxy),
		));
	}

	if let Some(Handler) = &Row.Handler {
		Members.push((
			String::from("Handler"),

			super::super::Value::Handler::Fn(Handler),
		));
	}

	Members.push((
		String::from("Cancellation"),

		super::super::Value::Cancellation::Fn(),
	));

	Members.push((
		String::from("Backpressure"),

		Value::Object(vec![
			(String::from("Mode"), Value::String(String::from("None"))),

			(String::from("Capacity"), Value::Number(0.0)),
		]),
	));

	Members.push((
		String::from("Reconnect"),

		Value::Object(vec![
			(String::from("Enabled"), Value::Bool(false)),

			(String::from("MaxAttempts"), Value::Number(0.0)),

			(String::from("DelayMilliseconds"), Value::Number(0.0)),
		]),
	));

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(Members)
}

use Common::Transport::Manifest::Entry::Channel;
