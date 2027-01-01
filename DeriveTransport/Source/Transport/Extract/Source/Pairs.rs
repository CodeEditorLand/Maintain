//! # DeriveTransport::Transport::Extract::Source::Pairs: Read a `const <Name>: &[(&str, &str)]` table into string pairs.
//!
//! ## Contract
//!
//! - `Fn`: read a `const <Name>: &[(&str, &str)]` table into string pairs.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Source`; the parent
//!   module owns the shared contract.

/// Read a `const <Name>: &[(&str, &str)]` table into string pairs.
pub fn Fn(
	Text: &str,

	Path: &str,

	Name: &str,
) -> Result<Vec<(String, String)>, String> {
	let File = syn::parse_file(Text).map_err(|Why| format!("{Path}: {Why}"))?;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		if Constant.ident != Name {
			continue;
		}

		let Expr = match &*Constant.expr {
			syn::Expr::Reference(Each) => &*Each.expr,

			Each => Each,
		};

		let syn::Expr::Array(Array) = Expr else {
			return Err(format!("{Path}: `{Name}` is not an array"));
		};

		let mut Out: Vec<(String, String)> = Vec::new();

		for Element in &Array.elems {
			let syn::Expr::Tuple(Tuple) = Element else {
				continue;
			};

			let mut Parts: Vec<String> = Vec::new();

			for Part in &Tuple.elems {
				let syn::Expr::Lit(Literal) = Part else {
					continue;
				};

				let syn::Lit::Str(Value) = &Literal.lit else {
					continue;
				};

				Parts.push(Value.value());
			}

			if Parts.len() == 2 {
				Out.push((Parts[0].clone(), Parts[1].clone()));
			}
		}

		return Ok(Out);
	}

	Err(format!("{Path}: no `{Name}` const"))
}
