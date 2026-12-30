//! # Repository::Lexeme: Repository's local lexeme registration
//!
//! ## Contract
//!
//! - `M!`: the local Factory lexicon: shared shapes plus `Take_Ok_Unless`.
//! - `Take_Ok_Unless(Value, Name, Cond, Fallback, Error_Body)`: expands to a
//!   `match` returning `Name` on `Ok`, `Fallback` on `Err(_)` when `Cond`
//!   holds, and `Error_Body` on the remaining `Err(Error)`.
//! - `MUST NOT` define crate-specific shapes other than `Take_Ok_Unless`;
//!   unknown lexemes fall back to the shared Factory lexicon.
//!
//! ## Limits
//!
//! - Does not add a shape for the value branch; `Take_Ok_Unless` only guards
//!   the `Err` arm.
//!
//! Because: one `Repository::Read::Walk::Tree` walk needs an `Err` arm guarded
//! by a condition that the shared `Take_Ok` cannot express.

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

use Lexeme::L;
