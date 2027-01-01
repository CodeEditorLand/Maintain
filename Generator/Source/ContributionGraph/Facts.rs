//! # ContributionGraph::Facts: the store-backed contribution table rows
//!
//! ## Contract
//!
//! - `Store_Rows(Root) -> Result<Vec<(&'static str, Vec<u8>)>, String>`:
//!   canonical bytes of the store-backed contribution tables (`commands`,
//!   `menus`, `keybindings`, `extensionpoints`, `contributions`) read from
//!   `Target/Knowledge.redb` through the typed `Store` readers, for derivation
//!   and provenance fingerprinting.
//! - `MUST` read the typed store tables; no JSON fact file is read.
//!
//! ## Limits
//!
//! - Fingerprinting helper only; Maintain's `ContributionGraph::Facts::Fn` owns
//!   the full canonical input read.

use std::path::Path;

/// Canonical bytes of the store-backed contribution tables, for derivation
/// fingerprinting. The rows are read from `Target/Knowledge.redb`; the store
/// is the only home of these tables.
pub fn Store_Rows(Root:&Path) -> Result<Vec<(&'static str, Vec<u8>)>, String> {

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Commands = Store::Contract::Command::Read(&Store)
		.map_err(|Why| format!("contribution commands fact: {Why}"))?;

	let Menus = Store::Inventory::Menu::Read(&Store)
		.map_err(|Why| format!("contribution menus fact: {Why}"))?;

	let Keybindings = Store::Inventory::Keybinding::Read(&Store)
		.map_err(|Why| format!("contribution keybindings fact: {Why}"))?;

	let ExtensionPoints = Store::Interface::ExtensionPoint::Read(&Store)
		.map_err(|Why| format!("contribution extensionpoints fact: {Why}"))?;

	let mut Out:Vec<(&'static str, Vec<u8>)> = Vec::with_capacity(5);

	for (Name, Bytes) in [
		("commands", serde_json::to_vec(&Commands)),

		("menus", serde_json::to_vec(&Menus)),

		("keybindings", serde_json::to_vec(&Keybindings)),

		("extensionpoints", serde_json::to_vec(&ExtensionPoints)),
	] {
		Out.push((
			Name,

			Bytes.map_err(|Why| {
				format!("contribution {Name} fingerprint: {Why}")
			})?,
		));
	}

	Out.push((
		"contributions",

		serde_json::to_vec(
			&Store::Upstream::Contribution::Value(&Store)
				.map_err(|Why| format!("contribution fact: {Why}"))?,
		)
		.map_err(|Why| format!("contribution fact fingerprint: {Why}"))?,
	));

	Ok(Out)
}
