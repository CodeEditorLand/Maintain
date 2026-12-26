//! # Codegen::Output::Transport::TypeScript::Row::Entry: the typed object of one entry row
//!
//! ## Contract
//!
//! - `Fn(Row:&Entry) -> Value`: the typed object of one entry row.

/// The typed object of one entry row.
pub fn Fn(Row:&Entry) -> Syntactic::TypeScript::Model::Value::Enum {

	let mut Members:Vec<(String, Value)> = vec![
		(String::from("ID"), Value::String(Row.ID.clone())),

		(String::from("Kind"), Value::String(format!("{:?}", Row.Kind))),

		(
			String::from("Direction"),

			Value::String(format!("{:?}", Row.Direction)),
		),

		(String::from("Wire"), Value::String(Row.Wire.AsStr().to_string())),

		(String::from("Shape"), super::super::Value::Shape::Fn(Row)),
	];

	if let Some(Proxy) = &Row.Proxy {
		Members.push((
			String::from("Proxy"),

			super::super::Value::Proxy::Fn(Proxy),
		));
	}

	Members.push((
		String::from("Handler"),

		super::super::Value::Handler::Fn(&Row.Handler),
	));

	if let Some(Claim) = &Row.EffectClaim {
		Members.push((
			String::from("EffectClaim"),

			Value::Object(vec![
				(String::from("Domain"), Value::String(Claim.Domain.clone())),

				(String::from("Method"), Value::String(Claim.Method.clone())),
			]),
		));
	}

	if let Some(ChannelID) = &Row.ChannelID {
		Members.push((
			String::from("ChannelId"),

			Value::String(ChannelID.AsStr().to_string()),
		));
	}

	Members.push((
		String::from("Cancellation"),

		super::super::Value::Cancellation::Fn(),
	));

	Members.push((
		String::from("Priority"),

		Value::String(PriorityName(&Row.Priority).to_string()),
	));

	Members.push((
		String::from("Owner"),

		Value::String(Row.Owner.AsStr().to_string()),
	));

	if !Row.Transports.is_empty() {
		Members.push((
			String::from("Transports"),

			Value::Array(
				Row.Transports
					.iter()
					.map(|Each| Value::String(Each.AsStr().to_string()))
					.collect(),
			),
		));
	}

	use Syntactic::TypeScript::Model::Value::Enum as Value;

	Value::Object(Members)
}

use Common::Transport::Manifest::Entry::{Entry, PriorityName};
