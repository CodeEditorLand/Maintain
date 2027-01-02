//! # ValidateModel::Parse::Rust::Expression::Bool_Lit: leaf

pub(in crate::Parse) fn Fn(Expr: &syn::Expr) -> Option<bool> {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Bool(Value) => Some(Value.value),

				_ => None,
			}
		},

		_ => None,
	}
}
