//! # Derive::Editor::Parse: one TypeScript text into an owned result
//!
//! ## Contract
//!
//! - `Visit<Out>::Fn(&self, Program) -> Result<Out, Vec<String>>`: reads the
//!   borrowed program while the arena is alive and returns owned data.
//! - `Fn(Text, FilePath, Visitor) -> Result<Out, Vec<String>>`: parses one
//!   source text through `Syntactic::TypeScript::Parse::File` (the one shared
//!   extension-to-`SourceType` mapping and OXC parse boundary) and hands the
//!   program to a `Visitor:Visit<Out>`, returning the visitor's owned result.
//! - `MUST` keep the arena inside `Fn`: no program or borrow from it escapes
//!   (mechanism: lifetime of the local `Allocator`).
//! - Refuses a parse with errors: returns the diagnostics as `Vec<String>` and
//!   never calls the visitor (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not return the AST or allocator; only the visitor's owned result
//!   leaves.
//! - Does not infer the language beyond the shared extension table in
//!   `Syntactic::TypeScript::SourceType`; `.ts`/`.mts`/`.cts` map to
//!   TypeScript, `.tsx` to TSX, `.mjs`/`.cjs` to their source types, `.jsx` to
//!   JSX, and `.js` and unknown extensions to `unambiguous`.
//!
//! Cohesive mechanism: `Visit` is the arena-safe visitor boundary; `Fn` calls
//! the shared `Syntactic::TypeScript::Parse` entry for both the source type and
//! the parse.

use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_parser::ParserReturn;

/// The one operation a caller may perform while the arena is alive.
///
/// The trait exists instead of a `for<'a> FnOnce(&Program<'a>)` bound so
/// that a closure with an inferred signature is not asked to prove a
/// higher-ranked lifetime it cannot name.
pub trait Visit<Out> {
	/// Read the program and return owned data.
	///
	/// # Errors
	///
	/// Returns `Err` with the visitor's diagnostics when the program cannot
	/// be projected.
	fn Fn(&self, Program:&Program<'_>) -> Result<Out, Vec<String>>;
}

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
		Syntactic::TypeScript::Parse::File(&Allocator, Text, FilePath);

	let Errors:Vec<String> = Syntactic::TypeScript::Parse::Diagnostics(&Return);

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	Visitor.Fn(&Return.program)
}
