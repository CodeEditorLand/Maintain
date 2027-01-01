//! # DeriveChannel::Channel::Extract::RouteTable::PathAttr: The `#[path = "..."]` value of one out-of-line module.
//!
//! ## Contract
//!
//! - `Fn`: the `#[path = "..."]` value of one out-of-line module, when it
//!   carries one.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// The `#[path = "..."]` value of one out-of-line module, when it carries one.
pub fn Fn(Module: &syn::ItemMod) -> Option<String> {
	for Attr in &Module.attrs {
		if !Attr.path().is_ident("path") {
			continue;
		}

		if let syn::Meta::NameValue(Pair) = &Attr.meta {
			if let syn::Expr::Lit(Lit) = &Pair.value {
				if let syn::Lit::Str(Text) = &Lit.lit {
					return Some(Text.value());
				}
			}
		}
	}

	None
}
