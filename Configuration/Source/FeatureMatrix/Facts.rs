//! # FeatureMatrix::Facts: VS Code knowledge counts from the Rest fact tables
//!
//! ## Contract
//!
//! - `Knowledge`: row counts for every table in `Contract::FactTables` and the
//!   `Side` distribution of the sided tables (`services`, `channels`,
//!   `commands`).
//! - `Read(Root)`: parse each JSON array once.
//!
//! ## Limits
//!
//! - Counts only; row-level identities stay owned by the Rest fact tables and
//!   `KnowledgeDce`/`ServiceGraph`.

use std::{collections::BTreeMap, path::Path};

/// The VS Code knowledge counts the matrix publishes.
#[derive(Clone, Debug, Default)]
pub struct Knowledge {
	pub Counts:BTreeMap<String, usize>,
	pub ServicesBySide:BTreeMap<String, usize>,
	pub ChannelsBySide:BTreeMap<String, usize>,
	pub CommandsBySide:BTreeMap<String, usize>,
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

/// Read every fact table's row count and the sided distributions.
///
/// # Errors
///
/// Returns a message naming the fact file when it cannot be read or is not a
/// JSON array.
pub fn Read(Root:&Path) -> Result<Knowledge, String> {
	let Dir = Root.join(super::Contract::FactsDirectory);

	let mut Knowledge = Knowledge::default();

	for Table in super::Contract::FactTables {
		let At = Dir.join(format!("{Table}.json"));

		let Text = std::fs::read_to_string(&At)
			.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

		let Value:serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

		let Rows = Value.as_array().ok_or_else(|| {
			format!("{}: fact table is not a JSON array", At.display())
		})?;

		Knowledge.Counts.insert((*Table).to_string(), Rows.len());

		if !super::Contract::SidedTables.contains(Table) {
			continue;
		}

		let mut By_Side:BTreeMap<String, usize> = BTreeMap::new();

		for Row in Rows {
			let Side = Row
				.get("Side")
				.and_then(serde_json::Value::as_str)
				.unwrap_or("unknown");

			*By_Side.entry(Side.to_string()).or_insert(0) += 1;
		}

		match *Table {
			"services" => Knowledge.ServicesBySide = By_Side,

			"channels" => Knowledge.ChannelsBySide = By_Side,

			"commands" => Knowledge.CommandsBySide = By_Side,

			_ => {},
		}
	}

	Ok(Knowledge)
}
