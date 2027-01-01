//! # DeriveChannel::Channel::Extract::AliasPairs: The string pairs of a `&[("Rust", "TypeScript"), ...]` initializer.
//!
//! ## Contract
//!
//! - `Fn`: the string pairs of a `&[("Rust", "TypeScript"), ...]` initializer.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

/// The string pairs of a `&[("Rust", "TypeScript"), ...]` initializer.
pub fn Fn(Expression: &syn::Expr) -> Option<Vec<(String, String)>> {
	match Expression {
		syn::Expr::Reference(Value) => {
			crate::Channel::Extract::AliasPairs::Fn(&Value.expr)
		},

		syn::Expr::Array(Value) => {
			let mut Pairs: Vec<(String, String)> = Vec::new();

			for Each in &Value.elems {
				let syn::Expr::Tuple(Tuple) = Each else {
					return None;
				};

				if Tuple.elems.len() != 2 {
					return None;
				}

				let mut Elements = Tuple.elems.iter();

				let Rust = ::Derive::Table::Str::Fn(Elements.next()?)?;

				Pairs.push((Rust, ::Derive::Table::Str::Fn(Elements.next()?)?));
			}

			Some(Pairs)
		},

		_ => None,
	}
}
