//! # Derive::Track::Extract::Dispatcher::Find: The outer `match MethodName` of one block.
//!
//! ## Contract
//!
//! - `Fn`: the outer `match MethodName` of one block.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Dispatcher`; the parent module owns
//!   the shared contract.

/// The outer `match MethodName` of one block.
pub(crate) fn Fn<'a>(Statements:&'a [Stmt]) -> Option<&'a syn::ExprMatch> {

	for Each in Statements {
		match Each {
			Stmt::Expr(Expr::Match(Value), _) => {
				match IsMethod(&Value.expr, "MethodName") {
					true => return Some(Value),

					false => {},
				}
			},

			_ => {},
		}
	}

	None
}

use syn::{Expr, Stmt};

use crate::Derive::Track::Extract::Form::IsMethod::Fn as IsMethod;
