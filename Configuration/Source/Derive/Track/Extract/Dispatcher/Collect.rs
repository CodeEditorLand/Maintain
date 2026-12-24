//! # Derive::Track::Extract::Dispatcher::Collect: Collect the `Try!`/`TryDeclining!` names in one statement list.
//!
//! ## Contract
//!
//! - `Fn`: collect the `Try!`/`TryDeclining!` names in one statement list,
//!   descending into the generated `if` branch that selects a domain through
//!   `EffectClaims::Domain`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Track::Extract::Dispatcher`; the parent module owns
//!   the shared contract.

use syn::{Expr, Stmt};

use crate::Derive::Track::Extract::Dispatcher::Collect_Else::Fn as Collect_Else;

/// Collect the `Try!`/`TryDeclining!` names in one statement list, descending
/// into the generated `if` branch that selects a domain through
/// `EffectClaims::Domain`.
pub(crate) fn Fn(
	Statements:&[Stmt],

	Names:&mut Vec<String>,
) -> Result<(), Vec<String>> {
	for Each in Statements {
		match Each {
			Stmt::Macro(Value) => {
				match Value.mac.path.is_ident("Try")
					|| Value.mac.path.is_ident("TryDeclining")
				{
					true => {
						match Value.mac.parse_body::<syn::Ident>() {
							Ok(Ident) => Names.push(Ident.to_string()),

							Err(Each) => {
								return Err(vec![format!(
									"`Try!` body: {Each}"
								)]);
							},
						}
					},

					false => {},
				}
			},

			Stmt::Expr(Expr::If(Value), _) => {
				Collect(Value.then_branch.stmts.as_slice(), Names)?;

				if let Some((_, Else)) = &Value.else_branch {
					Collect_Else(Else, Names)?;
				}
			},

			_ => {},
		}
	}

	Ok(())
}
