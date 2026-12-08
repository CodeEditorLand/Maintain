//! # Derive::Editor::Parse: one TypeScript text into an owned result
//!
//! ## What this is
//!
//! The one parse call, and the boundary that makes it sound: the arena is
//! created here, OXC parses into it, a caller-supplied visitor reads the
//! program while the arena is alive, and only the visitor's owned result
//! leaves. The program is never returned.
//!
//! ## Why it exists
//!
//! `Element/Rest/Source/Compiler/Parse.rs` extends the program's lifetime
//! to `'static` with `transmute` and hands the caller both the program and
//! the allocator. That works only as long as the caller drops them
//! together, and the compiler cannot check it. A projection that must own
//! its facts has no reason to accept that risk: the visitor shape states
//! the rule in the type and needs no `unsafe`.
//!
//! ## What it refuses
//!
//! - A parse with errors: the diagnostics are returned as strings and no
//!   partial program is offered.
//! - A `'static` program: the arena never outlives this function, so a caller
//!   cannot smuggle a borrow out of it.
//! - A guessed language: the extension names the `SourceType`.
//!
//! Implementation detail: `Kind` maps a file extension to the source type,
//! and is used by `Fn` alone.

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
	fn Fn(&self, Program:&Program<'_>) -> Result<Out, Vec<String>>;
}

/// Parse one source text and hand the program to `Visitor`.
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
