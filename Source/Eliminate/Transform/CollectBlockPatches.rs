//! # Eliminate::Transform::CollectBlockPatches: the deleted statements
//!
//! ## What this is
//!
//! Compare one original block with its mutated twin and emit a patch for
//! every original statement the mutated block no longer contains, matching
//! the survivors by their token text.
//!
//! ## Why it exists
//!
//! The eliminator removes statements, so the mutated block is a subsequence
//! of the original. Walking both with one cursor is what turns that
//! subsequence into a byte range per deleted statement.
//!
//! ## What it refuses
//!
//! - An inserted statement: only deletions are patched.
//! - A guessed range: a statement whose span does not resolve aborts the splice
//!   and forces the fallback.
//! - A nested miss: every surviving statement is recursed into.

use super::{CollectInnerBlockPatches, Patch, StmtTokensMatch};

/// Emit a patch for every statement the mutated block dropped.
pub fn Fn(
	OrigBlock:&syn::Block,

	MutBlock:&syn::Block,

	Source:&str,

	Patches:&mut Vec<Patch::Struct>,
) -> Option<()> {
	let mut OrigIdx = 0usize;

	for MutStmt in &MutBlock.stmts {
		while OrigIdx < OrigBlock.stmts.len() {
			let OrigStmt = &OrigBlock.stmts[OrigIdx];

			OrigIdx += 1;

			match StmtTokensMatch::Fn(OrigStmt, MutStmt) {
				true => break,

				false => {},
			}

			// The splice only deletes `let` bindings. A changed non-`let`
			// statement is a substitution the splice cannot represent, so
			// abort and let the `prettyplease` fallback rewrite the file.
			match OrigStmt {
				syn::Stmt::Local(_) => {},

				_ => return None,
			}

			let (Start, End) = Patch::Range::Fn(OrigStmt, Source)?;

			Patches.push(Patch::Struct {
				Start,

				End,

				Replacement:String::new(),
			});

			// The survivor may be the statement just skipped over.
			let NextIsSurvivor = OrigIdx < OrigBlock.stmts.len()
				&& StmtTokensMatch::Fn(&OrigBlock.stmts[OrigIdx], MutStmt);

			match NextIsSurvivor {
				true => break,

				false => {},
			}
		}

		CollectInnerBlockPatches::Fn(MutStmt, Source, Patches)?;
	}

	Some(())
}
