//! # DeriveSkyChannel::SkyChannel::RequestCollector::Wire: the `sky://` wire an expression resolves to
//!
//! ## Contract
//!
//! - `Wire`: the `sky://` wire an expression resolves to, when it resolves.

impl SkyChannelRequestCollector<'_> {
	/// The `sky://` wire an expression resolves to, when it resolves.
	pub fn Wire(&self, Expression: &syn::Expr) -> Option<String> {
		match Expression {
			syn::Expr::Lit(_) => ::Derive::Table::Str::Fn(Expression),

			syn::Expr::Paren(Value) => self.Wire(&Value.expr),

			syn::Expr::Reference(Value) => self.Wire(&Value.expr),

			syn::Expr::MethodCall(Value) => {
				match Value.method.to_string().as_str() {
					"AsStr" | "to_string" | "to_owned" => {
						self.Wire(&Value.receiver)
					},

					_ => None,
				}
			},

			syn::Expr::Path(Value) => {
				let Segments: Vec<String> = Value
					.path
					.segments
					.iter()
					.map(|Each| Each.ident.to_string())
					.collect();

				if Segments.len() == 1 {
					return self
						.Scopes
						.iter()
						.rev()
						.find_map(|Each| Each.get(&Segments[0]).cloned());
				}

				if Segments.len() >= 2 && Segments[Segments.len() - 2] == "Enum"
				{
					let Variant = &Segments[Segments.len() - 1];

					return self
						.Events
						.iter()
						.find(|Each| &Each.Variant == Variant)
						.map(|Each| Each.Wire.clone());
				}

				None
			},

			_ => None,
		}
	}
}

use super::Struct::SkyChannelRequestCollector;
