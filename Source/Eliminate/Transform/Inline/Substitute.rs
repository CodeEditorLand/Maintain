
//! # Eliminate::Transform::Inline::Substitute: replace the one read
//!
//! ## What this is
//!
//! Replace the first occurrence of an identifier in a statement slice with
//! an expression, whether the read is a plain path or an identifier token
//! inside a macro's stream.
//!
//! ## Why it exists
//!
//! The visitor stops at its first replacement, so the caller's count of one
//! is what guarantees the rest of the block keeps its meaning. Driving the
//! visitor here keeps the search and the rewrite in one place.
//!
//! ## What it refuses
//!
//! - A second replacement: the visitor stops once it has substituted.
//! - A skipped macro: a macro's token stream is searched too.
//! - A silent failure: `false` means nothing matched, so nothing changed.

use syn::{Expr, Stmt, visit_mut::VisitMut};

use super::Substitutor;

/// Substitute the first read of `Target` in `Stmts` with `Replacement`.
pub fn Fn(
	Stmts:&mut [Stmt],

	Target:&str,

	Replacement:&Expr,
) -> bool {
	let mut Visitor = Substitutor::Struct {
		Target,

		Replacement,

		Substituted:false,

		InBinaryOperandPosition:false,
	};

	for Statement in Stmts.iter_mut() {
		match Visitor.Substituted {
			true => break,

			false => {}
		}

		Visitor.visit_stmt_mut(Statement);
	}

	Visitor.Substituted
}
