//! # DeriveSkyChannel::SkyChannel::Extract::Listen::CallName: The identifier a call's callee names, when it names one.
//!
//! ## Contract
//!
//! - `Fn`: the identifier a call's callee names, when it names one.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen`; the parent
//!   module owns the shared contract.

/// The identifier a call's callee names, when it names one.
pub fn Fn(
	Callee: &Syntactic::TypeScript::Oxc::Ast::ast::Expression<'_>,
) -> Option<String> {
	match Callee {
		Syntactic::TypeScript::Oxc::Ast::ast::Expression::Identifier(Value) => {
			Some(Value.name.as_str().to_string())
		},

		Syntactic::TypeScript::Oxc::Ast::ast::Expression::StaticMemberExpression(Value) => {
			Some(Value.property.name.as_str().to_string())
		},

		_ => None,
	}
}
