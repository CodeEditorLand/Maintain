//! # Derive::Registration::Extract::Call::Name: The name an argument denotes, qualified when it is a member expression.
//!
//! ## Contract
//!
//! - `Fn`: the name an argument denotes, qualified when it is a member
//!   expression.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract::Call`; the parent module owns
//!   the shared contract.

/// The name an argument denotes, qualified when it is a member expression.
pub(crate) fn Fn(Value:&ast::Argument<'_>) -> Option<String> {

	match Value {
		ast::Argument::Identifier(Each) => Some(Each.name.to_string()),

		ast::Argument::StaticMemberExpression(Each) => {
			let Object = match &Each.object {
				ast::Expression::Identifier(Value) => Value.name.to_string(),

				_ => return None,
			};

			Some(format!("{Object}.{}", Each.property.name))
		},

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;
