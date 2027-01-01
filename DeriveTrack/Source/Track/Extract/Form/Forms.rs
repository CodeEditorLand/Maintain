//! # DeriveTrack::Track::Extract::Form::Forms: The predicate forms one `Matches` body states.
//!
//! ## Contract
//!
//! - `Fn`: the predicate forms one `Matches` body states.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Form`; the parent module owns the
//!   shared contract.

/// The predicate forms one `Matches` body states.
pub fn Fn(Statements:&[Stmt]) -> Vec<Predicate::ProjectPredicateEnum> {

	match Find(Statements) {
		Some(Value) => {
			let mut Forms:Vec<Predicate::ProjectPredicateEnum> = Vec::new();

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
												.map(Predicate::ProjectPredicateEnum::Exact),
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

				_ => vec![Predicate::ProjectPredicateEnum::Other("no predicate".to_string())],
			}
		},
	}
}

use syn::{Expr, Lit, Stmt};

use crate::Track::{
	Extract::{
		Dispatcher::Find::Fn as Find,
		Form::{ExprForms::Fn as ExprForms, Patterns::Fn as Patterns},
	},
	Project::Predicate,
};
