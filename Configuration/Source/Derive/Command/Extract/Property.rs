//! # Derive::Command::Extract::Property: One named property of an object literal.
//!
//! ## Contract
//!
//! - `Fn`: One named property of an object literal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared contract.

use oxc_ast::ast;

use crate::Derive::Command::Extract::Ident::Fn as Ident;

use crate::Derive::Command::Extract::Text::Fn as Text;

use crate::Derive::Command::Extract::Value::Fn as Value;

/// One named property of an object literal.
pub(crate) fn Fn<'a>(
	Object:&'a ast::ObjectExpression<'a>,

	Name:&str,
) -> Option<&'a ast::Expression<'a>> {
	for Each in &Object.properties {
		match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => {
				match (match &Value.key {
					ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.as_str()
					},

					// `PropertyKey` inherits the expression variants, so a
					// quoted key is a `StringLiteral` and not a separate
					// static variant.
					ast::PropertyKey::StringLiteral(Text) => {
						M!(Text.value.as_str() |> Default)
					},

					_ => continue,
				}) == Name
				{
					true => return Some(&Value.value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}
