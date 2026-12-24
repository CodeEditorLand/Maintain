//! # Derive::Track::Extract::Form::Arms: The operation literals one `CreateEffect` body implements.
//!
//! ## Contract
//!
//! - `Fn`: the operation literals one `CreateEffect` body implements.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Form`; the parent module owns the
//!   shared contract.

use syn::Stmt;

use crate::Derive::Track::Extract::Dispatcher::Find::Fn as Find;
use crate::Derive::Track::Extract::Form::Patterns::Fn as Patterns;

/// The operation literals one `CreateEffect` body implements.
pub(crate) fn Fn(Statements:&[Stmt]) -> Vec<String> {
	match Find(Statements) {
		Some(Value) => {
			let mut Operations:Vec<String> = Vec::new();

			for Arm in &Value.arms {
				Operations.extend(Patterns(&Arm.pat));
			}

			Operations
		},

		None => Vec::new(),
	}
}
