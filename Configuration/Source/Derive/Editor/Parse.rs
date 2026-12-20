//! # Derive::Editor::Parse: one TypeScript text into an owned result
//!
//! ## Contract
//!
//! - `Visit<Out>::Fn(&self, Program) -> Result<Out, Vec<String>>`: reads the
//!   borrowed program while the arena is alive and returns owned data.
//! - `Fn(Text, FilePath, Visitor) -> Result<Out, Vec<String>>`: parses one
//!   source text and hands the program to a `Visitor:Visit<Out>`, returning the
//!   visitor's owned result.
//! - `MUST` keep the arena inside `Fn`: no program or borrow from it escapes
//!   (mechanism: lifetime of the local `Allocator`).
//! - Refuses a parse with errors: returns the diagnostics as `Vec<String>` and
//!   never calls the visitor (mechanism: `Result` and `match`).
//!
//! ## Limits
//!
//! - Does not return the AST or allocator; only the visitor's owned result
//!   leaves.
//! - Does not infer the language beyond the extension table: `.ts`/`.mts` map
//!   to TypeScript, `.tsx` to TSX, `.mjs`/`.cjs` to their source types, `.jsx`
//!   to JSX, and `.js` and unknown extensions to `unambiguous`.
//!
//! Cohesive mechanism: `Visit` and `Fn` are the parse boundary; the private
//! `Kind` helper maps a file extension to the source type for `Fn`.

use oxc_allocator::Allocator;

use oxc_ast::ast::Program;

use oxc_parser::{Parser, ParserReturn};

use oxc_span::SourceType;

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
		Parser::new(&Allocator, Text, Kind(FilePath)).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	match Errors.is_empty() {
		true => {},

		false => {
			return Err(Errors);
		},
	}

	Visitor.Fn(&Return.program)
}

/// The source type the file's extension names.
fn Kind(FilePath:&str) -> SourceType {

	let Extension = std::path::Path::new(FilePath)
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("");

	match Extension {
		"ts" | "mts" => SourceType::ts(),

		"tsx" => SourceType::tsx(),

		"mjs" => SourceType::mjs(),

		"cjs" => SourceType::cjs(),

		"js" => SourceType::unambiguous(),

		"jsx" => SourceType::jsx(),

		_ => SourceType::unambiguous(),
	}
}
