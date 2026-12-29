//! # Derive::Implementation::Read::JSON: Resolve one legacy logical fact key or read a JSON array.
//!
//! ## Contract
//!
//! - `Fn`: the legacy logical keys under `Element/Rest/Generated/Fact/`
//!   (`schemas`, `surfaces`, `proxies`, `services`, `channels`, `events`) are
//!   derivation identifiers, not files: each resolves to its typed `Store`
//!   family rows in `Target/Knowledge.redb` through `JSON_Rows`. Any other
//!   repository-relative path is read as a JSON array file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// Resolve one legacy logical Rest fact key to typed redb rows, or read one
/// JSON array file for any other repository-relative path.
pub(crate) fn Fn<T:serde::de::DeserializeOwned>(
	LandRoot:&Path,

	Relative:&str,
) -> Result<Vec<T>, String> {
	let Store = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Table) = {
		let Eliminated:Option<Result<Vec<serde_json::Value>, String>> =
			match Relative {
				"Element/Rest/Generated/Fact/schemas.json" => {
					Some(Store::Contract::Schema::JSON_Rows(&Store))
				},

				"Element/Rest/Generated/Fact/surfaces.json" => {
					Some(Store::Inventory::Surface::JSON_Rows(&Store))
				},

				"Element/Rest/Generated/Fact/proxies.json" => {
					Some(Store::Contract::Proxy::JSON_Rows(&Store))
				},

				"Element/Rest/Generated/Fact/services.json" => {
					Some(Store::Contract::Service::JSON_Rows(&Store))
				},

				"Element/Rest/Generated/Fact/channels.json" => {
					Some(Store::Contract::Channel::JSON_Rows(&Store))
				},

				"Element/Rest/Generated/Fact/events.json" => {
					Some(Store::Lifecycle::Event::JSON_Rows(&Store))
				},

				_ => None,
			};

		Eliminated
	} {
		return serde_json::from_str(
			&serde_json::to_string(
				&Table.map_err(|Why| {
					format!("implementation: {Relative}: {Why}")
				})?,
			)
			.map_err(|Why| format!("implementation: {Relative}: {Why}"))?,
		)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"));
	}

	serde_json::from_str(&Read(LandRoot, Relative)?)
		.map_err(|Why| format!("implementation: {Relative}: {Why}"))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Read::Read::Fn as Read;
