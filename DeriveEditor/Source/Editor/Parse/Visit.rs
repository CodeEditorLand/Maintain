//! # DeriveEditor::Editor::Parse::Visit: The one operation a caller may perform while the arena is alive.
//!
//! ## Contract
//!
//! - `ParseVisit`: The one operation a caller may perform while the arena is
//!   alive.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Parse`; the parent module owns the
//!   shared contract.

/// The one operation a caller may perform while the arena is alive.
///
/// The trait exists instead of a `for<'a> FnOnce(&Program<'a>)` bound so
/// that a closure with an inferred signature is not asked to prove a
/// higher-ranked lifetime it cannot name.
pub trait ParseVisit<Out> {
	/// Read the program and return owned data.
	///
	/// # Errors
	///
	/// Returns `Err` with the visitor's diagnostics when the program cannot
	/// be projected.
	fn Fn(&self, Program: &Program<'_>) -> Result<Out, Vec<String>>;
}

use Syntactic::TypeScript::Oxc::Ast::ast::Program;
