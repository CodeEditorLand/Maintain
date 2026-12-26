//! # Derive::SkyChannel::Extract::Listen::CallName: The identifier a call's callee names, when it names one.
//!
//! ## Contract
//!
//! - `Fn`: the identifier a call's callee names, when it names one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Listen`; the parent module owns
//!   the shared contract.

/// The identifier a call's callee names, when it names one.
pub(crate) fn Fn(Callee:&oxc_ast::ast::Expression<'_>) -> Option<String> {

	match Callee {
		oxc_ast::ast::Expression::Identifier(Value) => {
			Some(Value.name.as_str().to_string())
		},

		oxc_ast::ast::Expression::StaticMemberExpression(Value) => {
			Some(Value.property.name.as_str().to_string())
		},

		_ => None,
	}
}
