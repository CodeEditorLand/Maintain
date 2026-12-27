//! # Oracle::Support::PatternName: a binding pattern's name
//!
//! ## Contract
//!
//! - `Fn(Text:&str, Pattern:&BindingPattern) -> String`: a binding pattern's
//!   name, or its source text when it is not an identifier.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Support`; the parent module owns the shared contract.

/// A binding pattern's name, or its source text when it is not an identifier.
pub(crate) fn Fn(Text:&str, Pattern:&BindingPattern) -> String {
	match Pattern {
		BindingPattern::BindingIdentifier(It) => It.name.to_string(),

		_ => Slice(Text, Pattern.span()).to_string(),
	}
}

use Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern;
use Syntactic::TypeScript::Oxc::GetSpan;

use crate::Oracle::Support::Slice::Fn as Slice;
