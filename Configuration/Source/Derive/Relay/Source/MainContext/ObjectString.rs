//! # Derive::Relay::Source::MainContext::ObjectString: One named string property of an object literal.
//!
//! ## Contract
//!
//! - `Fn`: One named string property of an object literal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source::MainContext`; the parent module owns the shared contract.

use oxc_ast::ast;


use crate::Derive::Relay::Source::MainContext::Struct;

/// One named string property of an object literal.
pub(crate) fn Fn(
	Object:&ast::ObjectExpression<'_>,

	Name:&str,
) -> Option<String> {
	for Property in &Object.properties {
		let ast::ObjectPropertyKind::ObjectProperty(Property) = Property
		else {
			continue;
		};

		let Key = match &Property.key {
			ast::PropertyKey::StaticIdentifier(Identifier) => {
				Identifier.name.as_str()
			},

			ast::PropertyKey::StringLiteral(Text) => {
				Text.value.as_str().unwrap_or("")
			},

			_ => continue,
		};

		if Key != Name {
			continue;
		}

		if let ast::Expression::StringLiteral(Text) = &Property.value {
			if let Some(Value) = Text.value.as_str() {
				return Some(Value.to_string());
			}
		}
	}

	None
}
