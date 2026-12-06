//! # Eliminate::Transform::TryBlockPreserve: one block, one text edit
//!
//! ## What this is
//!
//! The preserve path's core: collect the block's candidates, keep the first
//! one that is safe, read once, and not captured, then rewrite exactly two
//! ranges - the use statement and the `let` line that declared it.
//!
//! ## Why it exists
//!
//! Every other byte of the file is the author's. Locating the two statements
//! by their canonical text is what lets the edit happen without span data,
//! and editing the later range first is what keeps the earlier offset valid.
//!
//! ## What it refuses
//!
//! - A second use: the count must be exactly one.
//! - A loop body: moving the initialiser into a loop changes how often it runs,
//!   so the binding stays.
//! - A moved free variable: the initialiser stays where it is.
//! - A missing range: an unlocatable statement skips the candidate.

use crate::Eliminate::Result;
use super::{
	Collect,
	Count,
	Inline,
	Live,
	Safe,
	StmtNestedBlock,
	StmtToText,
	TryBlockPreserve,
};

/// Rewrite the first eligible binding in the block, or recurse.
pub fn Fn(
	Block:&syn::Block,

	Working:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> Result::Type<Option<String>> {
	let Candidates = Collect::Fn(Block, Options.InlineComments);

	for Candidate in &Candidates {
		match Safe::Fn(&Candidate.Initializer, Options.MaxSize) {
			true => {},

			false => continue,
		}

		let (RefCount, InClosure, InLoop) = Count::Fn(
			&Candidate.Identifier,
			&Block.stmts[Candidate.StmtIndex + 1..],
		);

		match RefCount != 1 || InClosure || InLoop {
			true => continue,

			false => {},
		}

		let StmtsAfter = &Block.stmts[Candidate.StmtIndex + 1..];

		let Site = Inline::Site::Fn(StmtsAfter, &Candidate.Identifier);

		match Live::Fn(&Candidate.Initializer, &StmtsAfter[..Site]) {
			true => {},

			false => continue,
		}

		// Clone the downstream statements and substitute in memory.
		let mut UseStmts:Vec<syn::Stmt> =
			Block.stmts[Candidate.StmtIndex + 1..].to_vec();

		match Inline::Substitute::Fn(
			&mut UseStmts,
			&Candidate.Identifier,
			&Candidate.Initializer,
		) {
			true => {},

			false => continue,
		}

		// Render the original let statement and the use statement to
		// canonical text so both can be located by a plain search.
		let LetText = StmtToText::Fn(&Block.stmts[Candidate.StmtIndex]);

		let UseOrigText =
			StmtToText::Fn(&Block.stmts[Candidate.StmtIndex + 1 + Site]);

		let UseNewText = StmtToText::Fn(&UseStmts[Site]);

		let LetPos = match Working.find(&LetText) {
			Some(Found) => Found,

			None => continue,
		};

		let SearchFrom = LetPos + LetText.len();

		let UseOffset = match Working[SearchFrom..].find(&UseOrigText) {
			Some(Found) => Found,

			None => continue,
		};

		let UsePos = SearchFrom + UseOffset;

		// Edit the use first: it sits after the let, so the let's byte
		// offsets stay valid.
		let mut Out = Working.to_owned();

		Out.replace_range(UsePos..UsePos + UseOrigText.len(), &UseNewText);

		let LetEnd = LetPos + LetText.len();

		let ExpandedLetEnd = match Out.as_bytes().get(LetEnd) {
			Some(Byte) => {
				match *Byte == b'\n' {
					true => LetEnd + 1,

					false => LetEnd,
				}
			},

			None => LetEnd,
		};

		Out.replace_range(LetPos..ExpandedLetEnd, "");

		return Ok(Some(Out));
	}

	// Recurse into directly nested blocks.
	for Stmt in &Block.stmts {
		let Nested = match StmtNestedBlock::Fn(Stmt) {
			Some(Found) => Found,

			None => continue,
		};

		let Deeper = TryBlockPreserve::Fn(Nested, Working, Options)?;

		match Deeper {
			Some(Next) => return Ok(Some(Next)),

			None => {},
		}
	}

	Ok(None)
}
