//! # DeriveChannel::Channel::Extract::Call: Read every `SkyEvent::Enum::<Variant>.AsStr()` call site.
//!
//! ## Contract
//!
//! - `Fn`: Read every `SkyEvent::Enum::<Variant>.AsStr()` call site.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

/// Read every `SkyEvent::Enum::<Variant>.AsStr()` call site.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Vec<Call::ProjectCall>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let mut Calls: Vec<Call::ProjectCall> = Vec::new();

	for Each in &Source.items {
		match Each {
			syn::Item::Fn(Value) => {
				crate::Channel::Extract::Call::Walk::Fn(
					&Value.block,
					&Value.sig.ident.to_string(),
					&mut Calls,
				);
			},

			// Most emitters are methods, not free functions: an `impl` block is
			// where a provider's call sites actually live.
			syn::Item::Impl(Value) => {
				for Member in &Value.items {
					match Member {
						syn::ImplItem::Fn(Function) => {
							crate::Channel::Extract::Call::Walk::Fn(
								&Function.block,
								&Function.sig.ident.to_string(),
								&mut Calls,
							);
						},

						_ => {},
					}
				}
			},

			_ => {},
		}
	}

	Ok(Calls)
}

#[path = "Call/Variant.rs"]
pub mod Variant;

#[path = "Call/Visit.rs"]
pub mod Visit;

#[path = "Call/Walk.rs"]
pub mod Walk;

use crate::Channel::Project::Call;
