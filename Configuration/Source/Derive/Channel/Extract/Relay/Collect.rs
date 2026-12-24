//! # Derive::Channel::Extract::Relay::Collect: Collect the relay pairs from one array of arrays.
//!
//! ## Contract
//!
//! - `Fn`: collect the relay pairs from one array of arrays.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Relay`; the parent module owns the
//!   shared contract.

use crate::Derive::Channel::Extract::Relay::Channel::Fn as Channel;
use crate::Derive::Channel::Project::{Event, Relay};

/// Collect the relay pairs from one array of arrays.
pub(crate) fn Fn<'a>(
	Elements:&'a [oxc_ast::ast::ArrayExpressionElement<'a>],

	Events:&[Event::Struct],

	Pairs:&mut Vec<Relay::Struct>,
) {
	for Each in Elements {
		let Inner = match Each {
			oxc_ast::ast::ArrayExpressionElement::ArrayExpression(Value) => {
				Value
			},

			_ => continue,
		};

		Pairs.push(Relay::Struct { Source: match Inner.elements.first() {
			Some(oxc_ast::ast::ArrayExpressionElement::StringLiteral(
				Value,
			)) => {
				match Value.value.as_str() {
					Some(Each) => Each.to_string(),

					None => continue,
				}
			},

			Some(
				oxc_ast::ast::ArrayExpressionElement::StaticMemberExpression(
					Value,
				),
			) => {
				let Variant = match &Value.object {
					oxc_ast::ast::Expression::Identifier(Object)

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
			Some(oxc_ast::ast::ArrayExpressionElement::CallExpression(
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
