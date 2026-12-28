//! # FeatureMatrix::Facts: VS Code knowledge counts from the Rest fact tables
//!
//! ## Contract
//!
//! - `Knowledge`: row counts for every table in `Contract::FactTables` and the
//!   `Side` distribution of the sided tables (`services`, `channels`,
//!   `commands`).
//! - `Read(Root)`: reads every scanned fact table and the `vscode-api` side
//!   pass as typed rows from `Target/Knowledge.redb` through the `Store` family
//!   `JSON_Rows` helper; the optional `packages` table is read from the fact
//!   directory when present.
//!
//! ## Limits
//!
//! - Counts only; row-level identities stay owned by the Rest fact tables and
//!   `KnowledgeDCE`/`ServiceGraph`.

use std::{collections::BTreeMap, path::Path};

/// The VS Code knowledge counts the matrix publishes.
#[derive(Clone, Debug, Default)]
pub struct Knowledge {

	pub Counts:BTreeMap<String, usize>,

	pub ServicesBySide:BTreeMap<String, usize>,

	pub ChannelsBySide:BTreeMap<String, usize>,

	pub CommandsBySide:BTreeMap<String, usize>,

	/// Optional tables that were absent from the fact snapshot (recorded as
	/// count 0 and reported as a non-fatal gap, never fabricated).
	pub Absent:Vec<String>,
}

impl Knowledge {

	/// Number of rows in a fact table (`0` when absent).
	pub fn Count(&self, Table:&str) -> usize {
		*self.Counts.get(Table).unwrap_or(&0)
	}

	/// Rows of one sided table reachable from `Sides` (`both` and `unknown`
	/// rows are always in scope).
	pub fn Slice(&self, Table:&str, Sides:&[&str]) -> usize {
		let By_Side = match Table {
			"services" => &self.ServicesBySide,

			"channels" => &self.ChannelsBySide,

			"commands" => &self.CommandsBySide,

			_ => return 0,
		};

		By_Side
			.iter()
			.filter(|(Side, _)| {
				matches!(Side.as_str(), "both" | "unknown")

					|| Sides.iter().any(|Each| *Each == Side.as_str())
			})
			.map(|(_, Count)| *Count)
			.sum()
	}
}

/// The typed store rows for one scanned fact table, when it is store-backed.
fn Store_Rows(
	Store:&Path,

	Table:&str,
) -> Option<Result<Vec<serde_json::Value>, String>> {

	match Table {
		"services" => Some(Store::Contract::Service::JSON_Rows(Store)),

		"channels" => Some(Store::Contract::Channel::JSON_Rows(Store)),

		"commands" => Some(Store::Contract::Command::JSON_Rows(Store)),

		"extensionpoints" => {
			Some(Store::Interface::ExtensionPoint::JSON_Rows(Store))
		},

		"conditions" => Some(Store::Contract::Condition::JSON_Rows(Store)),

		"keybindings" => Some(Store::Inventory::Keybinding::JSON_Rows(Store)),

		"menus" => Some(Store::Inventory::Menu::JSON_Rows(Store)),

		"surfaces" => Some(Store::Inventory::Surface::JSON_Rows(Store)),

		"proxies" => Some(Store::Contract::Proxy::JSON_Rows(Store)),

		"statefamilies" => {
			Some(Store::Lifecycle::StateFamily::JSON_Rows(Store))
		},

		"mined" => Some(Store::Knowledge::Mined::JSON_Rows(Store)),

		"vscode-api" => Some(Store::Upstream::VSCodeAPI::JSON_Rows(Store)),

		"packages" => Some(Store::Upstream::PackageReach::JSON_Rows(Store)),

		_ => None,
	}
}

/// Read every fact table's row count and the sided distributions.
///
/// # Errors
///
/// Returns a message naming the fact table when its store rows cannot be read
/// or its remaining JSON file cannot be read or is not a JSON array.
pub fn Read(Root:&Path) -> Result<Knowledge, String> {

	let Dir = Root.join(super::Contract::FactsDirectory);

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut Knowledge = Knowledge::default();

	let Tables =
		super::Contract::FactTables.iter().map(|Each| (*Each, false)).chain(
			super::Contract::OptionalFactTables
				.iter()
				.map(|Each| (*Each, true)),
		);

	for (Table, Optional) in Tables {
		let Rows:Vec<serde_json::Value> = if let Some(Result) =
			Store_Rows(&Store, Table)

		{
			Result.map_err(|Cause| {
				format!("{Table} in {}: {Cause}", Store.display())
			})?
		} else {
			let At = Dir.join(format!("{Table}.json"));

			let Text = match std::fs::read_to_string(&At) {
				Ok(Text) => Text,

				Err(Cause) => {
					if Optional && Cause.kind() == std::io::ErrorKind::NotFound
					{
						// Honest absence: record 0 rows and report the gap;
						// never fabricate rows for a table plain `Rest Fact`
						// omits.
						Knowledge.Counts.insert(Table.to_string(), 0);

						Knowledge.Absent.push(Table.to_string());

						continue;
					}

					return Err(format!("{}: {Cause}", At.display()));
				},
			};

			let Value:serde_json::Value = serde_json::from_str(&Text)
				.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			Value.as_array().cloned().ok_or_else(|| {
				format!("{}: fact table is not a JSON array", At.display())
			})?
		};

		Knowledge.Counts.insert(Table.to_string(), Rows.len());

		if !super::Contract::SidedTables.contains(&Table) {
			continue;
		}

		let mut By_Side:BTreeMap<String, usize> = BTreeMap::new();

		for Row in &Rows {
			let Side = Row
				.get("Side")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("unknown");

			*By_Side.entry(Side.to_string()).or_insert(0) += 1;
		}

		match Table {
			"services" => Knowledge.ServicesBySide = By_Side,

			"channels" => Knowledge.ChannelsBySide = By_Side,

			"commands" => Knowledge.CommandsBySide = By_Side,

			_ => {},
		}
	}

	Ok(Knowledge)
}
