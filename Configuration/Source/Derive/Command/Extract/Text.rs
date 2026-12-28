//! # Derive::Command::Extract::Text: The string literal an argument is, when it is one.
//!
//! ## Contract
//!
//! - `Fn`: The string literal an argument is, when it is one.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// The string literal an argument is, when it is one.
pub(crate) fn Fn<'a>(Argument:&'a ast::Argument<'a>) -> Option<&'a str> {

	match Argument {
		ast::Argument::StringLiteral(Value) => Value.value.as_str(),

		_ => None,
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast;

use crate::Derive::Command::Extract::Value::Fn as Value;
