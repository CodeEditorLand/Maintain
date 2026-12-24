//! # Derive::SkyChannel::Extract::Listen::FirstArgument: The first argument as a string, when it is a string literal.
//!
//! ## Contract
//!
//! - `Fn`: the first argument as a string, when it is a string literal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

/// The first argument as a string, when it is a string literal.
pub(crate) fn Fn(
	Arguments:&[oxc_ast::ast::Argument<'_>],
) -> Option<String> {
	match Arguments.first() {
		Some(oxc_ast::ast::Argument::StringLiteral(Value)) => {
			Value.value.as_str().map(|Each| Each.to_string())
		},

		_ => None,
	}
}
