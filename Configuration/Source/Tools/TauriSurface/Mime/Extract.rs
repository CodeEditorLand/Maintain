//! # Tools::TauriSurface::Mime::Extract: extract `("ext", "type")` rows from the `ROWS` expression.
//!
//! ## Contract
//!
//! - `Fn`: Extract `("ext", "type")` rows from the `ROWS` expression.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Extract `("ext", "type")` rows from the `ROWS` expression.
pub(in crate::Tools::TauriSurface) fn Fn(Expr: &syn::Expr, Rows: &mut Vec<MIMERow>) -> bool {
	match Expr {
		syn::Expr::Reference(Reference) => {
			ExtractMIMEExpr(&Reference.expr, Rows)
		},

		syn::Expr::Array(Array) => {
			for Element in &Array.elems {
				let syn::Expr::Tuple(Tuple) = Element else {
					return false;
				};

				if Tuple.elems.len() != 2 {
					return false;
				}

				let Some(syn::Expr::Lit(First)) = Tuple.elems.first() else {
					return false;
				};

				let Some(syn::Expr::Lit(Second)) = Tuple.elems.get(1) else {
					return false;
				};

				let (syn::Lit::Str(Extension), syn::Lit::Str(MediaType)) =
					(&First.lit, &Second.lit)
				else {
					return false;
				};

				Rows.push(MIMERow {
					Extension: Extension.value(),

					MediaType: MediaType.value(),
				});
			}

			true
		},

		_ => false,
	}
}

use crate::Tools::TauriSurface::Mime::MIMERow::Struct as MIMERow;
