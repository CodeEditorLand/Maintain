
//! # Eliminate::Transform::Inline::Site: where the one read happens
//!
//! ## What this is
//!
//! The index, within a slice of statements, of the first one that reads the
//! target identifier.
//!
//! ## Why it exists
//!
//! The free-variable check reads only the statements between the declaration
//! and the use site, so the boundary has to be found before the check can
//! run. When nothing reads the name the answer is one past the end, which
//! makes the checked slice the whole rest of the block - the conservative
//! choice.
//!
//! ## What it refuses
//!
//! - A guessed site: the answer is measured by the counter.
//! - A short slice: an unfound name returns the slice length.
//! - A second scan: one pass over the statements.

use syn::Stmt;

use crate::Eliminate::Transform::Count;

/// The index of the first statement that reads `Target`.
pub fn Fn(Stmts:&[Stmt], Target:&str) -> usize {
	for (Index, Statement) in Stmts.iter().enumerate() {
		let (Refs, ..) =
			Count::Fn(Target, std::slice::from_ref(Statement));

		match Refs > 0 {
			true => return Index,

			false => {}
		}
	}

	Stmts.len()
}
