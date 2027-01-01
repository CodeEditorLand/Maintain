//! # Derive::Command::Extract::Property: One named property of an object literal.
//!
//! ## Contract
//!
//! - `Fn`: One named property of an object literal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// One named property of an object literal.
pub fn Fn<'a>(
	Object: &'a ast::ObjectExpression<'a>,

	Name: &str,
) -> Option<&'a ast::Expression<'a>> {
	for Each in &Object.properties {
		match Each {
			ast::ObjectPropertyKind::ObjectProperty(Value) => {
				match (match &Value.key {
					ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.as_str()
					},

					// A quoted key is a static string literal; the inherited
					// expression variant covers computed keys.
					ast::PropertyKey::StaticStringLiteral(Text) => {
						M!(Text.value.as_str() |> Default)
					},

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

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Command::Extract::{
	Ident::Fn as Ident,
	Text::Fn as Text,
	Value::Fn as Value,
};
