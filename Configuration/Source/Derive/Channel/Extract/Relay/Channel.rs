//! # Derive::Channel::Extract::Relay::Channel: The string literal an argument is, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: the string literal an argument is, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Relay`; the parent module owns the
//!   shared contract.

/// The string literal an argument is, when it is one.
pub(crate) fn Fn<'a>(
	Argument:&'a oxc_ast::ast::Argument<'a>,
) -> Option<&'a str> {

	match Argument {
		oxc_ast::ast::Argument::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}
