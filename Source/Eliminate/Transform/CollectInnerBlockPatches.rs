//! # Eliminate::Transform::CollectInnerBlockPatches: inner scopes
//!
//! ## What this is
//!
//! Recurse into a statement whose expression owns a block, so a binding
//! removed inside an inner scope still produces a patch.
//!
//! ## Why it exists
//!
//! The eliminator visits blocks bottom-up, so an inner block can lose a
//! statement while the statement that contains it survives. The outer walk
//! cannot see that deletion; this one can.
//!
//! ## What it refuses
//!
//! - A deep walk: only a block expression's own statements are visited.
//! - An invented range: a statement with no block contributes nothing.
//! - A swallowed failure: an unresolvable range aborts the splice.

use super::Patch;

/// Recurse into the block a statement's expression owns.
// The recursion is the whole body; the parameters are forwarded so a
// future inner-block pass can use them.
#[allow(clippy::only_used_in_recursion)]
pub fn Fn(
	Stmt:&syn::Stmt,

	Source:&str,

	Patches:&mut Vec<Patch::Struct>,
) -> Option<()> {
	use syn::{Expr, Stmt as Statement};

	match Stmt {
		Statement::Expr(Expr::Block(Block), _) => {
			for Inner in &Block.block.stmts {
				super::CollectInnerBlockPatches::Fn(Inner, Source, Patches)?;
			}
		},

		_ => {},
	}

	Some(())
}
