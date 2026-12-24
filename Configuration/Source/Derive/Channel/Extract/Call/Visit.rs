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

			Fn(&Value.receiver, Function, Calls);

			for Arg in &Value.args {
				Fn(Arg, Function, Calls);
			}
		},

		syn::Expr::Call(Value) => {
			Fn(&Value.func, Function, Calls);

			for Arg in &Value.args {
				Fn(Arg, Function, Calls);
			}
		},

		syn::Expr::Block(Value) => Walk(&Value.block, Function, Calls),

		// `.await`, `?`, casts and control flow all wrap the expression that
		// carries the call; without these arms the walk stops at the wrapper.
		syn::Expr::Await(Value) => Fn(&Value.base, Function, Calls),

		syn::Expr::Try(Value) => Fn(&Value.expr, Function, Calls),

		syn::Expr::Cast(Value) => Fn(&Value.expr, Function, Calls),

		syn::Expr::Assign(Value) => {
			Fn(&Value.left, Function, Calls);

			Fn(&Value.right, Function, Calls);
		},

		syn::Expr::If(Value) => {
			Fn(&Value.cond, Function, Calls);

			Walk(&Value.then_branch, Function, Calls);

			match &Value.else_branch {
				Some((_, Each)) => Fn(Each, Function, Calls),

				None => {},
			}
		},

		syn::Expr::Match(Value) => {
			Fn(&Value.expr, Function, Calls);

			for Arm in &Value.arms {
				Fn(&Arm.body, Function, Calls);
			}
		},

		syn::Expr::Paren(Value) => Fn(&Value.expr, Function, Calls),

		syn::Expr::Reference(Value) => Fn(&Value.expr, Function, Calls),

		syn::Expr::Unary(Value) => Fn(&Value.expr, Function, Calls),

		_ => {},
	}
}
