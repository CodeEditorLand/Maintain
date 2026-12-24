//! # Derive::Track::Extract::Form::ExprForms: The predicate forms one expression states, when the predicate is not a match.
//!
//! ## Contract
//!
//! - `Fn`: the predicate forms one expression states, when the predicate is not
//!   a match.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Form`; the parent module owns the
//!   shared contract.

use syn::Expr;

use crate::Derive::Track::Extract::Form::IsMethod::Fn as IsMethod;
use crate::Derive::Track::Extract::Form::Literal::Fn as Literal;
use crate::Derive::Track::Extract::Form::Text::Fn as Text;
use crate::Derive::Track::Project::Predicate;

/// The predicate forms one expression states, when the predicate is not a
/// match.
pub(crate) fn Fn(Expression:&Expr) -> Vec<Predicate::Enum> {
	match Expression {
		Expr::Paren(Each) => {
			crate::Derive::Track::Extract::Form::ExprForms::Fn(&Each.expr)
		},

		Expr::Binary(Each) => {
			match Each.op {
				syn::BinOp::Or(_) => {
					let mut Forms =
						crate::Derive::Track::Extract::Form::ExprForms::Fn(&Each.left);

					Forms.extend(
						crate::Derive::Track::Extract::Form::ExprForms::Fn(&Each.right),
					);

					Forms
				},

				syn::BinOp::Eq(_) => {
					match (
						IsMethod(&Each.left, "MethodName"),
						Literal(&Each.right),
					) {
						(true, Some(Text)) => {
							vec![Predicate::Enum::Exact(Text)]
						},

						_ => {
							match (
								IsMethod(&Each.right, "MethodName"),
								Literal(&Each.left),
							) {
								(true, Some(Text)) => {
									vec![Predicate::Enum::Exact(Text)]
								},

								_ => {
									vec![Predicate::Enum::Other(Text(
										Expression,
									))]
								},
							}
						},
					}
				},

				_ => vec![Predicate::Enum::Other(Text(Expression))],
			}
		},

		Expr::MethodCall(Each) => {
			match (Each.method.to_string().as_str(), Each.args.first()) {
				("starts_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![Predicate::Enum::Prefix(Text)],

						None => vec![Predicate::Enum::Other(Text(Expression))],
					}
				},

				("ends_with", Some(Value)) => {
					match Literal(Value) {
						Some(Text) => vec![Predicate::Enum::Suffix(Text)],

						None => vec![Predicate::Enum::Other(Text(Expression))],
					}
				},

				_ => vec![Predicate::Enum::Other(Text(Expression))],
			}
		},

		_ => vec![Predicate::Enum::Other(Text(Expression))],
	}
}
