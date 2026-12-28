//! # Derive::Track::Extract::Dispatcher::Collect_Else: Collect from the `else` arm of a generated branch.
//!
//! ## Contract
//!
//! - `Fn`: collect from the `else` arm of a generated branch.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Dispatcher`; the parent module owns
//!   the shared contract.

/// Collect from the `else` arm of a generated branch.
pub(crate) fn Fn(
	Expression:&Expr,

	Names:&mut Vec<String>,
) -> Result<(), Vec<String>> {

	match Expression {
		Expr::If(Value) => {
			Collect(Value.then_branch.stmts.as_slice(), Names)?;

			if let Some((_, Else)) = &Value.else_branch {
				crate::Derive::Track::Extract::Dispatcher::Collect_Else::Fn(
					Else, Names,
				)?;
			}

			Ok(())
		},

		Expr::Block(Value) => Collect(Value.block.stmts.as_slice(), Names),

		_ => Ok(()),
	}
}

use syn::Expr;

use crate::Derive::Track::Extract::Dispatcher::Collect::Fn as Collect;
