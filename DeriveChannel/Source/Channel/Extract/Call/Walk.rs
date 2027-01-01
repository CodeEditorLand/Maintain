//! # DeriveChannel::Channel::Extract::Call::Walk: Walk one block for variant uses.
//!
//! ## Contract
//!
//! - `Fn`: Walk one block for variant uses.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Call`; the parent module
//!   owns the shared contract.

/// Walk one block for variant uses.
pub fn Fn(
	Block: &syn::Block,

	Function: &str,

	Calls: &mut Vec<Call::ProjectCall>,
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

use crate::Channel::{Extract::Call::Visit::Fn as Visit, Project::Call};
