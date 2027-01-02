//! # ValidateModel::Parse::Rust::Expression::Count_String_Literals: leaf

pub(in crate::Parse) fn Fn(Expr: &syn::Expr) -> usize {
	match Expr {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(_) => 1,

				_ => 0,
			}
		},

		syn::Expr::Array(Value) => {
			Value.elems.iter().map(Fn).sum()
		},

		syn::Expr::Tuple(Value) => {
			Value.elems.iter().map(Fn).sum()
		},

		syn::Expr::Reference(Value) => Fn(&Value.expr),

		syn::Expr::Paren(Value) => Fn(&Value.expr),

		syn::Expr::Group(Value) => Fn(&Value.expr),

		_ => 0,
	}
}
