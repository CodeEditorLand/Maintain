//! # DeriveTrack::Track::Extract::Form::ExprForms: The predicate forms one expression states, when the predicate is not a match.
//!
//! ## Contract
//!
//! - `Fn`: the predicate forms one expression states, when the predicate is not
//!   a match.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTrack::Track::Extract::Form`; the parent module owns
//!   the shared contract.

/// The predicate forms one expression states, when the predicate is not a
/// match.
pub fn Fn(Expression: &Expr) -> Vec<Predicate::ProjectPredicateEnum> {
	match Expression {
		Expr::Paren(Each) => {
			crate::Track::Extract::Form::ExprForms::Fn(&Each.expr)
		},

		Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::Or(_) => {
					let mut Forms =
						crate::Track::Extract::Form::ExprForms::Fn(&Each.left);

					Forms.extend(crate::Track::Extract::Form::ExprForms::Fn(
						&Each.right,
					));

					Forms
				},

				syn::BinOp::Eq(_) => {
					match (
						IsMethod(&Each.left, "MethodName"),
						Literal(&Each.right),
					) {
						(true, Some(Text)) => {
							vec![Predicate::ProjectPredicateEnum::Exact(Text)]
						},

						_ => {
							match (
								IsMethod(&Each.right, "MethodName"),
								Literal(&Each.left),
							) {
								(true, Some(Text)) => {
									vec![
										Predicate::ProjectPredicateEnum::Exact(
											Text,
										),
									]
								},

								_ => {
									vec![
										Predicate::ProjectPredicateEnum::Other(
											Text(Expression),
										),
									]
								},
							}
						},
					}
				},

				_ => {
					vec![Predicate::ProjectPredicateEnum::Other(Text(
						Expression,
					))]
				},
			}
		},

		Expr::MethodCall(Each) => {
			match (Each.method.to_string().as_str(), Each.args.first()) {
				("starts_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => {
							vec![Predicate::ProjectPredicateEnum::Prefix(Text)]
						},

						None => {
							vec![Predicate::ProjectPredicateEnum::Other(Text(
								Expression,
							))]
						},
					}
				},

				("ends_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => {
							vec![Predicate::ProjectPredicateEnum::Suffix(Text)]
						},

						None => {
							vec![Predicate::ProjectPredicateEnum::Other(Text(
								Expression,
							))]
						},
					}
				},

				_ => {
					vec![Predicate::ProjectPredicateEnum::Other(Text(
						Expression,
					))]
				},
			}
		},

		_ => vec![Predicate::ProjectPredicateEnum::Other(Text(Expression))],
	}
}

use syn::Expr;

use crate::Track::{
	Extract::Form::{
		IsMethod::Fn as IsMethod,
		Literal::Fn as Literal,
		Text::Fn as Text,
	},
	Project::Predicate,
};
