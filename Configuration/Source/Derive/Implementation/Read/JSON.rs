//! # Derive::Implementation::Read::JSON: Read one repository-relative fact table or JSON array.
//!
//! ## Contract
//!
//! - `Fn`: reads the migrated Rest fact tables (`schemas`, `surfaces`,
//!   `proxies`, `services`, `channels`, `events`) as typed rows from
//!   `Target/Knowledge.redb` through the `Store` family readers and
//!   `JSON_Rows`; any other repository-relative path is read as a JSON array
//!   file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// Read one repository-relative fact table or JSON array.
pub(crate) fn Fn<T:serde::de::DeserializeOwned>(
	LandRoot:&Path,

	Relative:&str,
) -> Result<Vec<T>, String> {

	let Store = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Table:Option<Result<Vec<serde_json::Value>, String>> = match Relative {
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

	if let Some(Table) = Table {
		let Values = Table
			.map_err(|Why| format!("implementation: {Relative}: {Why}"))?;

		let Text = serde_json::to_string(&Values)
			.map_err(|Why| format!("implementation: {Relative}: {Why}"))?;

		return serde_json::from_str(&Text)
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
