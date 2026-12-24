//! # Derive::Channel::Extract::Call::Visit: Walk one expression for variant uses.
//!
//! ## Contract
//!
//! - `Fn`: Walk one expression for variant uses.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::Call`; the parent module owns the
//!   shared contract.

use crate::Derive::Channel::Extract::Call::Variant::Fn as Variant;
use crate::Derive::Channel::Extract::Call::Walk::Fn as Walk;
use crate::Derive::Channel::Project::Call;

/// Walk one expression for variant uses.
pub(crate) fn Fn(
	Expression:&syn::Expr,
	Function:&str,
	Calls:&mut Vec<Call::Struct>,
) {
	match Expression {
		syn::Expr::MethodCall(Value) => {
			match Value.method.to_string().as_str() {
				"AsStr" => {
					match Variant(&Value.receiver) {
						Some(Name) => {
							Calls.push(Call::Struct {
								Function:Function.to_string(),

								Variant:Name,
							})
						},

						None => {},
					}
				},

				_ => {},
			}

			Visit(&Value.receiver, Function, Calls);

			for Arg in &Value.args {
				Visit(Arg, Function, Calls);
			}
		},

		syn::Expr::Call(Value) => {
			Visit(&Value.func, Function, Calls);

			for Arg in &Value.args {
				Visit(Arg, Function, Calls);
			}
		},

		syn::Expr::Block(Value) => Walk(&Value.block, Function, Calls),

		// `.await`, `?`, casts and control flow all wrap the expression that
		// carries the call; without these arms the walk stops at the wrapper.
		syn::Expr::Await(Value) => Visit(&Value.base, Function, Calls),

		syn::Expr::Try(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Cast(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Assign(Value) => {
			Visit(&Value.left, Function, Calls);

			Visit(&Value.right, Function, Calls);
		},

		syn::Expr::If(Value) => {
			Visit(&Value.cond, Function, Calls);

			Walk(&Value.then_branch, Function, Calls);

			match &Value.else_branch {
				Some((_, Each)) => Visit(Each, Function, Calls),

				None => {},
			}
		},

		syn::Expr::Match(Value) => {
			Visit(&Value.expr, Function, Calls);

			for Arm in &Value.arms {
				Visit(&Arm.body, Function, Calls);
			}
		},

		syn::Expr::Paren(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Reference(Value) => Visit(&Value.expr, Function, Calls),

		syn::Expr::Unary(Value) => Visit(&Value.expr, Function, Calls),

		_ => {},
	}
}
