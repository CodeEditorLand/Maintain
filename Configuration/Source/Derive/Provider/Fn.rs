//! # Derive::Provider::Fn: Derive the provider rows from the channel swallow policy.
//!
//! ## Contract
//!
//! - `Fn`: Derive the provider rows from the channel swallow policy.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Provider`; the parent module owns the shared
//!   contract.

/// Derive the provider rows from the channel swallow policy.
///
/// # Errors
///
/// Returns `Err` when `Channel.rs` cannot be read or its `Route::Swallow`
/// table cannot be extracted.
pub fn Fn(
	LandRoot:&Path,
) -> Result<Vec<Store::Inventory::Provider::Type>, String> {

	let At = LandRoot.join(Source);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let (_, _, _, Swallows) = RouteTable::Fn::Fn(LandRoot, &Text, Source)
		.map_err(|Each| Each.join("; "))?;

	let mut Out:Vec<Store::Inventory::Provider::Type> =
		Vec::with_capacity(Swallows.len());

	for Each in Swallows {
		let ID = Store::Inventory::Provider::ID_Of::Fn(
			"RendererMain",

			&Each.Channel,

			"",
		);

		let mut Row = Store::Inventory::Provider::Type {
			Channel:Each.Channel,

			Checks:Vec::new(),

			Digest:String::new(),

			Handler:String::new(),

			ID,

			Kind:Each.Kind,

			Method:String::new(),

			Mock:String::new(),

			Owner:Each.Owner,

			Plane:String::from("RendererMain"),

			State:String::from("Active"),
		};

		Row.Digest = Store::Inventory::Provider::Digest_For::Fn(&Row);

		Out.push(Row);
	}

	Ok(Out)
}

use std::path::Path;

use crate::Derive::{
	Channel::Extract::RouteTable,
	Provider::Source::Const as Source,
};
