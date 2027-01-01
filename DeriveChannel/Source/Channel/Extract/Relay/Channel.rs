//! # DeriveChannel::Channel::Extract::Relay::Channel: The string literal an argument is, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: the string literal an argument is, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Relay`; the parent module owns the
//!   shared contract.

/// The string literal an argument is, when it is one.
pub fn Fn<'a>(
	Argument:&'a Syntactic::TypeScript::Oxc::Ast::ast::Argument<'a>,
) -> Option<&'a str> {

	match Argument {
		Syntactic::TypeScript::Oxc::Ast::ast::Argument::StringLiteral(
			Value,
		) => Value.value.as_str(),

		_ => None,
	}
}
