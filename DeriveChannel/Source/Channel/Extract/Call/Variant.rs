//! # DeriveChannel::Channel::Extract::Call::Variant: The variant a `SkyEvent::Enum::<Variant>` path names.
//!
//! ## Contract
//!
//! - `Fn`: the variant a `SkyEvent::Enum::<Variant>` path names.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::Call`; the parent module
//!   owns the shared contract.

/// The variant a `SkyEvent::Enum::<Variant>` path names.
pub fn Fn(Expression: &syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Path(Value) => {
			let Segments: Vec<String> = Value
				.path
				.segments
				.iter()
				.map(|Each| Each.ident.to_string())
				.collect();

			match Segments.len() >= 3 && Segments[Segments.len() - 2] == "Enum"
			{
				true => Some(Segments[Segments.len() - 1].clone()),

				false => None,
			}
		},

		_ => None,
	}
}
