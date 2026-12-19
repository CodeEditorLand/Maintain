//! # Eliminate::Transform::Eligible: the bindings a block may inline
//!
//! ## What this is
//!
//! Every `let` binding in a block that passes all four predicates - small and
//! safe, read exactly once, not read inside a closure or a loop, and with
//! every free variable of its initialiser still live at the use site - paired
//! with the index of the statement that reads it.
//!
//! ## Why it exists
//!
//! The AST rewriter and the byte-preserving splice must agree on what may be
//! inlined; a disagreement would make one path rewrite code the other keeps.
//! One predicate over the same checks is the contract.
//!
//! ## What this refuses
//!
//! - A literal in a loop: a literal has no side effect, so it may move into the
//!   loop body; any other initialiser stays outside.
//! - A shadowed read: the counter and the live check decide.
//! - A second site: the statement index is the one read the count allowed.
//! - A reordered effect: an initialiser that calls, allocates or borrows a
//!   temporary (`Safe::Pure` is false) may only move into the statement that
//!   immediately follows the binding; moving it past another statement would
//!   reorder its side effects. A pure initialiser (a name, literal or field of
//!   one) may move to any later site the live check allows.
//! - A duplicated effect: an impure initialiser stays out of a loop body or a
//!   closure body, where the move would run it zero or many times; a closure
//!   only accepts a literal or a bare path, because a field read moved into a
//!   `move` closure would capture the whole base value instead of the field.

use crate::Eliminate::Options;
use super::{Candidate, Collect, Count, Live, Safe, Site};

/// One binding that passed every predicate and the statement that reads it.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The binding: its name, statement index and cloned initialiser.
	pub Candidate:Candidate::Struct,

	/// The index of the reading statement, relative to the statements after
	/// the binding.
	pub Site:usize,
}

/// Every eligible binding in `Block`, in statement order.
pub fn Fn(Block:&syn::Block, Options:&Options::Struct) -> Vec<Struct> {
	let Candidates = Collect::Fn(Block, Options.InlineComments);

	let mut Found = Vec::new();

	for Candidate in Candidates {
		match Safe::Fn(&Candidate.Initializer, Options.MaxSize) {
			true => {},

			false => continue,
		}

		// A pure initialiser (a name, literal or field of one) may move past
		// other statements; anything else may only move into the statement
		// that immediately follows the binding.
		let Pure = Safe::Pure(&Candidate.Initializer);

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let (RefCount, InClosure, InLoop) =
			Count::Fn(&Candidate.Identifier, StmtsAfter);

		let LoopUnsafe = InLoop && !Pure;

		let ClosureUnsafe = InClosure
			&& !matches!(
				&Candidate.Initializer,
				syn::Expr::Lit(_) | syn::Expr::Path(_)
			);

		match RefCount != 1 || ClosureUnsafe || LoopUnsafe {
			true => continue,

			false => {},
		}

		let Site = Site::Fn(StmtsAfter, &Candidate.Identifier);

		let Reordered = !Pure && Site != 0;

		match Reordered {
			true => continue,

			false => {},
		}

		match Live::Fn(&Candidate.Initializer, &StmtsAfter[..Site]) {
			true => {},

			false => continue,
		}

		let UseStmt = M!(Take_Some_Or(StmtsAfter.get(Site), Each, continue));

		match Live::AtUse(&Candidate.Initializer, UseStmt) {
			true => {},

			false => continue,
		}

		Found.push(Struct { Candidate, Site });
	}

	Found
}
