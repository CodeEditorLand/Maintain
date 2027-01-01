//! # Derive::Table::Array: the array a constant initialiser spells
//!
//! ## Contract
//!
//! - `Fn(Expression:&syn::Expr, Path:&str) -> Result<&syn::ExprArray,
//!   Vec<String>>`: unwrap `&[...]` or `[...]` into the array expression; any
//!   other initialiser is refused naming `Path`.
//! - `MUST` accept both a reference to an array and a bare array (mechanism:
//!   the `Expr::Reference` and `Expr::Array` arms).
//!
//! ## Limits
//!
//! - Does not evaluate a constant path or a function call; those are refused
//!   rather than guessed.

/// The array expression a constant initialises.
///
/// # Errors
///
/// Returns `Err` naming `Path` when `Expression` is neither an array nor a
/// reference to one.
pub fn Fn<'a>(
	Expression: &'a syn::Expr,

	Path: &str,
) -> Result<&'a syn::ExprArray, Vec<String>> {
	match Expression {
		syn::Expr::Reference(Value) => {
			match &*Value.expr {
				syn::Expr::Array(Value) => Ok(Value),

				_ => Err(vec![format!("{Path}: initialiser is not an array")]),
			}
		},

		syn::Expr::Array(Value) => Ok(Value),

		_ => Err(vec![format!("{Path}: initialiser is not an array")]),
	}
}
