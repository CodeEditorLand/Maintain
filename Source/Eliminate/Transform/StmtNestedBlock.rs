//! # Eliminate::Transform::StmtNestedBlock: the block a statement owns
//!
//! ## What this is
//!
//! Return the block a statement's expression carries, for the six expression
//! forms that own one: block, `if`, `loop`, `while`, `for` and `unsafe`.
//!
//! ## Why it exists
//!
//! The preserve path rewrites text, so a binding inside a nested block has
//! to be found by descending. This is the one place that knows which
//! expressions are worth descending into.
//!
//! ## What it refuses
//!
//! - A match arm: its bodies are not returned.
//! - A closure body: a captured binding is not a candidate.
//! - A panic: an expression with no block is `None`.

/// The block a statement's expression owns, when it owns one.
pub fn Fn(Stmt:&syn::Stmt) -> Option<&syn::Block> {
	match Stmt {
		syn::Stmt::Expr(Expr, _) => {
			match Expr {
				syn::Expr::Block(Block) => Some(&Block.block),

				syn::Expr::If(Branch) => Some(&Branch.then_branch),

				syn::Expr::Loop(Loop) => Some(&Loop.body),

				syn::Expr::While(While) => Some(&While.body),

				syn::Expr::ForLoop(Loop) => Some(&Loop.body),

				syn::Expr::Unsafe(Unsafe) => Some(&Unsafe.block),

				_ => None,
			}
		},

		_ => None,
	}
}
