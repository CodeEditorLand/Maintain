//! # DeriveChannel::Channel::Extract::RouteTable::Const: The initialiser of one named constant in the module's items.
//!
//! ## Contract
//!
//! - `Fn`: the initialiser of one named constant in the module's items.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// The initialiser of one named constant in the module's items.
pub fn Fn<'a>(Items: &'a [syn::Item], Name: &str) -> Option<&'a syn::Expr> {
	Items.iter().find_map(|Item| {
		match Item {
			syn::Item::Const(Value) if Value.ident == Name => {
				Some(Value.expr.as_ref())
			},

			_ => None,
		}
	})
}
