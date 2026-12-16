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
//! ## What it refuses
//!
//! - A literal in a loop: a literal has no side effect, so it may move into the
//!   loop body; any other initialiser stays outside.
//! - A shadowed read: the counter and the live check decide.
//! - A second site: the statement index is the one read the count allowed.
//! - A later site: only the statement that immediately follows the binding is a
//!   safe target; moving an initialiser past another statement can reorder its
//!   side effects.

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

		// `--Strict`: only a pure initialiser may move; a call, method,
		// macro or block can create a temporary whose borrow a use site
		// relies on, and inlining it shortens that lifetime.
		match Options.Strict && !Safe::Pure(&Candidate.Initializer) {
			true => continue,

			false => {},
		}

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let (RefCount, InClosure, InLoop) =
			Count::Fn(&Candidate.Identifier, StmtsAfter);

		let LoopUnsafe =
			InLoop && !matches!(&Candidate.Initializer, syn::Expr::Lit(_));

		match RefCount != 1 || InClosure || LoopUnsafe {
			true => continue,

			false => {},
		}

		let Site = Site::Fn(StmtsAfter, &Candidate.Identifier);

		// Only the statement that immediately follows the binding is a
		// safe target unless the initialiser is pure: moving a call past
		// another statement can reorder its side effects.
		match Site != 0 && !Safe::Pure(&Candidate.Initializer) {
			true => continue,

			false => {},
		}

		match Live::Fn(&Candidate.Initializer, &StmtsAfter[..Site]) {
			true => {},

			false => continue,
		}

		let UseStmt = match StmtsAfter.get(Site) {
			Some(Each) => Each,

			None => continue,
		};

		match Live::AtUse(&Candidate.Initializer, UseStmt) {
			true => {},

			false => continue,
		}

		Found.push(Struct { Candidate, Site });
	}

	Found
}
