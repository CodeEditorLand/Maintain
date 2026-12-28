//! # Derive::Table::Str: the string a literal expression holds
//!
//! ## Contract
//!
//! - `Fn(Expression:&syn::Expr) -> Option<String>`: return the value of a
//!   string literal (plain or raw), and `None` for every other expression.
//! - `MUST` return the decoded value, so a raw string `r#"{"a":1}"#` yields
//!   `{"a":1}` (mechanism: `syn::LitStr::value`).
//!
//! ## Limits
//!
//! - Does not evaluate a macro, a constant path or a concatenation; those yield
//!   `None` and the caller decides whether that is a refusal.

/// The string a literal expression holds, when it is one.
pub fn Fn(Expression:&syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Lit(Value) => {
			match &Value.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

		_ => None,
	}
}
