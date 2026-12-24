//! # Derive::Channel::Extract::Call::Walk: Walk one block for variant uses.
//!
//! ## Contract
//!
//! - `Fn`: Walk one block for variant uses.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Call`; the parent module owns the
//!   shared contract.

/// Walk one block for variant uses.
pub(crate) fn Fn(
	Block:&syn::Block,
	Function:&str,
	Calls:&mut Vec<Call::Struct>,
) {
	for Each in &Block.stmts {
		match Each {
			syn::Stmt::Local(Value) => {
				match &Value.init {
					Some(Value) => Visit(&Value.expr, Function, Calls),

					None => {},
				}
			},

			syn::Stmt::Expr(Value, _) => Visit(Value, Function, Calls),

			_ => {},
		}
	}
}

use crate::Derive::Channel::Extract::Call::Visit::Fn as Visit;
use crate::Derive::Channel::Project::Call;
