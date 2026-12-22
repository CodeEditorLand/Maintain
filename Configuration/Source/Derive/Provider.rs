//! # Derive::Provider: provider rows derived from the channel swallow policy
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Result<Vec<Store::Provider::Type>, String>`: read
//!   `Element/Common/Configuration/Source/IPC/Channel.rs` through
//!   `Derive::Channel::Extract::RouteTable`, turn each `Route::Swallow`
//!   `(Channel, Kind, Owner)` row into a `RendererMain` provider row with an
//!   empty method, handler and mock, state `Active` and a sealed digest.
//! - `MUST` derive every row from `Route::Swallow`, never from a hand table
//!   (mechanism: the single `RouteTable::Fn` call).
//! - `MUST` compute the digest with `Store::Provider::Digest_For` so every row
//!   validates through `Store::Provider::Validate` (mechanism: `Digest_For`).
//! - Refuses an unreadable source or a malformed `Route` table as `Err(String)`
//!   naming the path (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Produces only the `RendererMain` plane's channel-level rows; method-level
//!   providers, handlers and mocks are not derived from any source table.
//! - Does not validate the rows; the caller validates before writing.
//!
//! Because: the swallow policy is declared once in `Common::Route::Swallow`,
//! so the store's provider rows are a projection of that table instead of a
//! second hand-kept list.

use std::path::Path;

use crate::Derive::Channel::Extract::RouteTable;

/// The single source of truth for the Wind ↔ Mountain IPC channel registry.
const Source:&str = "Element/Common/Configuration/Source/IPC/Channel.rs";

/// Derive the provider rows from the channel swallow policy.
///
/// # Errors
///
/// Returns `Err` when `Channel.rs` cannot be read or its `Route::Swallow`
/// table cannot be extracted.
pub fn Fn(LandRoot:&Path) -> Result<Vec<Store::Provider::Type>, String> {

	let At = LandRoot.join(Source);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Why| format!("{}: {Why}", At.display()))?;

	let (_, _, _, Swallows) =
		RouteTable::Fn(&Text, Source).map_err(|Each| Each.join("; "))?;

	let mut Out:Vec<Store::Provider::Type> = Vec::with_capacity(Swallows.len());

	for Each in Swallows {
		let ID = Store::Provider::Id_Of("RendererMain", &Each.Channel, "");

		let mut Row = Store::Provider::Type {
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

		Row.Digest = Store::Provider::Digest_For(&Row);

		Out.push(Row);
	}

	Ok(Out)
}
