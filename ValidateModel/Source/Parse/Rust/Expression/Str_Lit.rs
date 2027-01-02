//! # ValidateModel::Parse::Rust::Expression::Str_Lit: leaf

pub(in crate::Parse) fn Fn(Expr: &syn::Expr) -> Option<String> {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

		_ => None,
	}
}
