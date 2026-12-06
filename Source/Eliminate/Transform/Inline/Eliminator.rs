//! # Eliminate::Transform::Inline::Eliminator: remove, bottom-up
//!
//! ## What this is
//!
//! The `VisitMut` transformer: for every block, innermost first, collect the
//! candidates, keep the first one that is safe, read once and not captured,
//! substitute it, and remove its declaration. Repeat until a block yields
//! nothing.
//!
//! ## Why it exists
//!
//! Removing one binding can make the next one single-use, so a block has to
//! be revisited after every removal. Processing inner blocks first is what
//! lets an inner removal expose an outer one.
//!
//! ## What it refuses
//!
//! - A top-down visit: the inner block is processed first.
//! - A second substitute: the visitor stops at its first replacement.
//! - A silent success: `Changed` is the only signal that anything moved.

use syn::visit_mut::{VisitMut, visit_block_mut};

use crate::Eliminate::Transform::{Collect, Count, Live, Safe};
use super::{Site, Substitute};

/// The transformer that removes single-use bindings.
pub struct Struct<'a> {
	/// True when at least one binding was removed.
	pub Changed:bool,

	Options:&'a crate::Eliminate::Options::Struct,
}

impl<'a> Struct<'a> {
	/// A transformer for one pass over one tree.
	pub fn New(Options:&'a crate::Eliminate::Options::Struct) -> Self {
		Self { Changed:false, Options }
	}

	/// Remove bindings from one block until none is eligible.
	fn EliminateBlock(&mut self, Block:&mut syn::Block) {
		loop {
			let Candidates = Collect::Fn(Block, self.Options.InlineComments);

			let mut DidChange = false;

			for Candidate in &Candidates {
				match Safe::Fn(&Candidate.Initializer, self.Options.MaxSize) {
					true => {},

					false => continue,
				}

				let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

				let (RefCount, InClosure, InLoop) =
					Count::Fn(&Candidate.Identifier, StmtsAfter);

				// A literal initialiser has no side effects, so moving it
				// into a loop body cannot change how often it runs.
				let LoopUnsafe = InLoop
					&& !matches!(&Candidate.Initializer, syn::Expr::Lit(_));

				match RefCount != 1 || InClosure || LoopUnsafe {
					true => continue,

					false => {},
				}

				// The statements between the declaration and the use site
				// are what the free-variable check reads.
				let SiteIndex = Site::Fn(StmtsAfter, &Candidate.Identifier);

				match Live::Fn(&Candidate.Initializer, &StmtsAfter[..SiteIndex])
				{
					true => {},

					false => continue,
				}

				let Substituted = Substitute::Fn(
					&mut Block.stmts[Candidate.StmtIndex + 1..],
					&Candidate.Identifier,
					&Candidate.Initializer,
				);

				match Substituted {
					true => {
						Block.stmts.remove(Candidate.StmtIndex);

						self.Changed = true;

						DidChange = true;

						break;
					},

					false => {},
				}
			}

			match DidChange {
				true => {},

				false => break,
			}
		}
	}
}

impl<'a> VisitMut for Struct<'a> {
	fn visit_block_mut(&mut self, Block:&mut syn::Block) {
		// Bottom-up: the inner blocks are processed before this one.
		visit_block_mut(self, Block);

		self.EliminateBlock(Block);
	}
}
