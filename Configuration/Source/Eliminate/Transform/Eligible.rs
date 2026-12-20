//! # Eliminate::Transform::Eligible: the bindings a block may inline
//!
//! ## Contract
//!
//! - `Struct`: one eligible binding (`Candidate`) and the `Site` index of the
//!   statement that reads it, relative to the statements after the binding.
//! - `Fn(Block:&Block, Options:&Options::Struct) -> Vec<Struct>`: every
//!   eligible binding in `Block`, in statement order.
//! - `MUST` accept a binding only when `Safe::Fn` passes, `Count::Fn` reports
//!   exactly one read, the initialiser is `Safe::Pure`, a loop read has a
//!   literal initialiser, a closure read has a literal or bare-path
//!   initialiser, a non-movable initialiser (`Safe::Movable`) sits in the
//!   statement immediately after the binding, `Live::Fn` and `Live::AtUse`
//!   pass, and `Find::Fn` plus `Splice::Fn` accept the read (mechanism:
//!   `continue` guards).
//! - `MUST NOT` inline an impure initialiser: a call, method, macro, operator,
//!   constructor or block can create a temporary whose borrow a use site relies
//!   on, and inlining it into a statement whose earlier operands evaluate first
//!   would also reorder its side effects.
//!
//! ## Limits
//!
//! - Does not rewrite anything; `Rewrite` and `PreservePass` apply the
//!   decision.
//! - Does not check whether the read sits in a borrowing position; that is
//!   `Splice`'s question over `Find`'s answer.
//! - Does not search for a second read; any count other than one refuses the
//!   binding.
//!
//! Because: the AST rewriter and the byte-preserving splice must inline the
//! same set, so the decision is stated once.

use crate::Eliminate::Options;
use super::{Candidate, Collect, Count, Find, Live, Safe, Site, Splice};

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

		// Only a plain initialiser may move: a call, method, macro, operator,
		// constructor or block can create a temporary whose borrow a use site
		// relies on, and inlining it into a statement whose earlier operands
		// evaluate first would also reorder its side effects.
		match Safe::Pure(&Candidate.Initializer) {
			true => {},

			false => continue,
		}

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let (RefCount, InClosure, InLoop) =
			Count::Fn(&Candidate.Identifier, StmtsAfter);

		let LoopUnsafe =
			InLoop && !matches!(&Candidate.Initializer, syn::Expr::Lit(_));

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

		// A field read copies the field and leaves the base movable, so it
		// may not move past a statement that could move the base.
		let Reordered = !Safe::Movable(&Candidate.Initializer) && Site != 0;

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

		let Some(Located) =
			Find::Fn(UseStmt, &Candidate.Identifier, &Candidate.Initializer)
		else {
			continue;
		};

		match Splice::Fn(&Candidate.Initializer, UseStmt, &Located) {
			true => {},

			false => continue,
		}

		Found.push(Struct { Candidate, Site });
	}

	Found
}
