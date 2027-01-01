//! # Implementation::Record::State::Counts: The derived counts.
//!
//! ## Contract
//!
//! - `StateCountsRow`: The derived counts.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::State`; the parent module owns the
//!   shared contract.

/// The derived counts.
#[derive(Clone, Serialize)]
pub struct StateCountsRow {
	/// Total rows.
	pub Total: usize,

	/// Rows by state.
	pub ByState: BBTreeMap<String, usize>,

	/// Rows by stage.
	pub ByStage: BBTreeMap<String, usize>,

	/// Rows by kind.
	pub ByKind: BBTreeMap<String, usize>,

	/// Rows by provider.
	pub ByProvider: BBTreeMap<String, usize>,

	/// Rows whose owning path is in an active task scope.
	pub InFlight: usize,

	/// The table pins the ledger agrees with.
	pub Pins: BBTreeMap<String, usize>,
}

// Canonical ImplementationStateCountsRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateCountsRowKind,
	"ImplementationStateCountsRow",
	StateCountsRow,
	Columns = [
		"Total",
		"ByState",
		"ByStage",
		"ByKind",
		"ByProvider",
		"InFlight",
		"Pins"
	]
);

/// Canonical Container row for one StateCountsRow.
pub type StateCountsRowContainer = Carrier::Row<StateCountsRowKind>;

impl StateCountsRow {
	/// Wraps this StateCountsRow row as one canonical Container row.
	pub fn As_Container(&self) -> StateCountsRowContainer {
		StateCountsRowContainer::From_Body(
			format!("ImplementationStateCountsRow:{}", self.Total),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use serde::Serialize;
