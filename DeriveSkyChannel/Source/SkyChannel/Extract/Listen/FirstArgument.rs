//! # DeriveSkyChannel::SkyChannel::Extract::Listen::FirstArgument: The first argument as a string, when it is a string literal.
//!
//! ## Contract
//!
//! - `Fn`: the first argument as a string, when it is a string literal.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Listen`; the parent
//!   module owns the shared contract.

/// The first argument as a string, when it is a string literal.
pub fn Fn(
	Arguments: &[Syntactic::TypeScript::Oxc::Ast::ast::Argument<'_>],
) -> Option<String> {
	match Arguments.first() {
		Some(
			Syntactic::TypeScript::Oxc::Ast::ast::Argument::StringLiteral(
				Value,
			),
		) => Value.value.as_str().map(|Each| Each.to_string()),

		_ => None,
	}
}
