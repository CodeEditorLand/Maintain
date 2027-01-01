//! # DeriveChannel::Channel::Extract::Relay::Collect: Collect the relay pairs from one array of arrays.
//!
//! ## Contract
//!
//! - `Fn`: collect the relay pairs from one array of arrays.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Relay`; the parent module
//!   owns the shared contract.

/// Collect the relay pairs from one array of arrays.
pub fn Fn<'a>(
	Elements:&'a [Syntactic::TypeScript::Oxc::Ast::ast::ArrayExpressionElement<'a>],

	Events: &[Event::ProjectEventRow],

	Pairs: &mut Vec<Relay::ProjectRelay>,
) {
	for Each in Elements {
		let Inner = match Each {
			Syntactic::TypeScript::Oxc::Ast::ast::ArrayExpressionElement::ArrayExpression(Value) => {
				Value
			},

			_ => continue,
		};

		Pairs.push(Relay::ProjectRelay { Source: match Inner.elements.first() {
			Some(Syntactic::TypeScript::Oxc::Ast::ast::ArrayExpressionElement::StringLiteral(
				Value,
			)) => {
				match Value.value.as_str() {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			Some(
				Syntactic::TypeScript::Oxc::Ast::ast::ArrayExpressionElement::StaticMemberExpression(
					Value,
				),
			) => {
				let Variant = match &Value.object {
					Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Object)

						if Object.name.as_str() == "SkyEvent" =>
					{
						Value.property.name.as_str()
					},

					_ => continue,
				};

				match Events.iter().find(|Each| Each.Variant == Variant) {
					Some(Each) => Each.Wire.clone(),

					None => continue,
				}
			},

			_ => continue,
		}, Target: match Inner.elements.get(1) {
			Some(Syntactic::TypeScript::Oxc::Ast::ast::ArrayExpressionElement::CallExpression(
				Value,
			)) => {
				match Value.arguments.first().and_then(Channel) {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			_ => continue,
		} });
	}
}

use crate::Channel::{
	Extract::Relay::Channel::Fn as Channel,
	Project::{Event, Relay},
};
