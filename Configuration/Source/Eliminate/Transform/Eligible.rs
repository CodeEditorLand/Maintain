//! # Eliminate::Transform::Eligible: the bindings a block may inline
//!
//! ## Contract
//!
//! - `Struct`: one eligible binding (`Candidate`) and the `Site` index of the
//!   statement that reads it, relative to the statements after the binding.
//! - `Fn(Block:&Block, Options:&Options::Struct) -> Vec<Struct>`: every
//!   eligible binding in `Block`, in statement order.
//! - `MUST` accept a binding only when `Safe::Fn` passes, `Count::Fn` reports
//!   exactly one read, a loop read has a pure initialiser, a closure read has a
//!   literal or bare-path initialiser, a pure initialiser or the statement
//!   immediately after the binding holds the read, and `Live::Fn` and
//!   `Live::AtUse` pass (mechanism: `continue` guards).
//!
//! ## Limits
//!
//! - Does not rewrite anything; `Rewrite` and `PreservePass` apply the
//!   decision.
//! - Does not check whether the read sits in a borrowing position; the caller
//!   checks `Find::Struct::Borrow`.
//! - Does not search for a second read; any count other than one refuses the
//!   binding.
//!
//! Because: the AST rewriter and the byte-preserving splice must inline the
//! same set, so the decision is stated once.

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
