//! # Performance::Metrics::Budget::Validate: structural findings of the budget table
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: structural findings for empty/duplicate IDs, empty
//!   titles or units and non-positive tolerances.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Structural findings of the budget table.
pub fn Fn() -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let mut Seen: BBTreeMap<&str, ()> = BBTreeMap::new();

	for Row in Rows() {
		if Row.ID.is_empty() {
			Findings.push(String::from("empty budget id"));
		}

		if Seen.insert(Row.ID, ()).is_some() {
			Findings.push(format!("duplicate budget id `{}`", Row.ID));
		}

		if Row.Title.is_empty() || Row.Unit.is_empty() {
			Findings.push(format!(
				"budget `{}` has an empty title or unit",
				Row.ID
			));
		}

		if Row.Regression_Basis_Points == 0 || Row.Improvement_Basis_Points == 0
		{
			Findings.push(format!(
				"budget `{}` has a non-relative zero tolerance",
				Row.ID
			));
		}
	}

	Findings
}

use bbtree::unsync::BBTreeMap;

use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
