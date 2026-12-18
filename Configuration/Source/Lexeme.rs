//! # Maintain::Lexeme: Maintain's local lexeme
//!
//! ## What this is
//!
//! Maintain's local `M!` lexeme: the shared Factory lexicon plus the one
//! Maintain-only shape `Take_Ok_Unless`.
//!
//! ## Why it exists
//!
//! The crate's call sites read `M!(...)` for the shared shapes, and one
//! `Repository::Tree` walk needs an `Err` arm guarded by a condition that the
//! shared `Take_Ok` cannot express.
//!
//! ## What it refuses
//!
//! - Crate-specific shapes other than `Take_Ok_Unless`: unknown lexemes fall
//!   back to the shared Factory lexicon.

use FactoryMacro::L;

L! {
	local M

	// `match Value { Ok(Name) => Name, Err(_) if Cond => Fallback, Err(Error) => Error_Body }`
	shape Take_Ok_Unless(Value, Name, Cond, Fallback, Error_Body) = quote {
		match #Value {
			Ok(#Name) => #Name,

			Err(_) if #Cond => #Fallback,

			Err(Error) => #Error_Body
		}
	};
}
