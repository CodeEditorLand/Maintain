//! # Derive::Track::Extract::Form::Forms: The predicate forms one `Matches` body states.
//!
//! ## Contract
//!
//! - `Fn`: the predicate forms one `Matches` body states.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Form`; the parent module owns the
//!   shared contract.

/// The predicate forms one `Matches` body states.
pub(crate) fn Fn(Statements:&[Stmt]) -> Vec<Predicate::Enum> {
	match Find(Statements) {
		Some(Value) => {
			let mut Forms:Vec<Predicate::Enum> = Vec::new();

			for Arm in &Value.arms {
				match &*Arm.body {
					Expr::Lit(Value) => {
						match &Value.lit {
							Lit::Bool(Bool) => {
								match Bool.value {
									true => {
										Forms.extend(
											Patterns(&Arm.pat)
												.into_iter()
												.map(Predicate::Enum::Exact),
										)
									},

									false => {},
								}
							},

							_ => {},
						}
					},

					_ => {},
				}
			}

			Forms
		},

		None => {
			match Statements.last() {
				Some(Stmt::Expr(Value, _)) => ExprForms(Value),

				_ => vec![Predicate::Enum::Other("no predicate".to_string())],
			}
		},
	}
}

use syn::{Expr, Lit, Stmt};

use crate::Derive::Track::Extract::Dispatcher::Find::Fn as Find;
use crate::Derive::Track::Extract::Form::ExprForms::Fn as ExprForms;
use crate::Derive::Track::Extract::Form::Patterns::Fn as Patterns;
use crate::Derive::Track::Project::Predicate;
