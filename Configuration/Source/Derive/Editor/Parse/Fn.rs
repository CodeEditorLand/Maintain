//! # Derive::Editor::Parse::Fn: Parse one source text and hand the program to `Visitor`.
//!
//! ## Contract
//!
//! - `Fn`: Parse one source text and hand the program to `Visitor`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Editor::Parse`; the parent module owns the shared
//!   contract.

/// Parse one source text and hand the program to `Visitor`.
///
/// # Errors
///
/// Returns `Err` with the parser diagnostics when `Text` does not parse.
pub fn Fn<Out, Visitor:Visit<Out>>(
	Text:&str,

	FilePath:&str,

	Visitor:Visitor,
) -> Result<Out, Vec<String>> {
	let Allocator = Allocator::default();

	let Return:ParserReturn =
		Syntactic::TypeScript::Parse::File::Fn(&Allocator, Text, FilePath);

	let Errors:Vec<String> =
		Syntactic::TypeScript::Parse::Diagnostics::Fn(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	Visitor.Fn(&Return.program)
}

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Parser::ParserReturn;

use crate::Derive::Editor::Parse::Visit::Trait as Visit;
