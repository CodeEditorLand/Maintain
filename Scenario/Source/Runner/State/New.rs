//! # Scenario::Runner::State::New: build the empty state carrying the report timestamp and scenario ID
//!
//! ## Contract
//!
//! - `Method`: Builds the empty state carrying `Generated_At` and
//!   `Scenario_ID`; every acquired resource starts absent or empty.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::State`; the parent module owns the shared
//!   contract.

impl Struct {
	/// Builds the empty state carrying the report timestamp and scenario ID.
	pub(in crate::Runner) fn New(
		Generated_At: String,

		Scenario_ID: String,
	) -> Self {
		Self {
			Generated_At,

			Scenario_ID,

			Environment: None,

			Gate: None,

			Package: None,

			Extensions: None,

			Planned_Run: None,

			Located: None,

			Summary: None,

			Repl: None,

			CDP: None,

			Launched: None,

			Owned: Vec::new(),

			Fixtures: Vec::new(),

			Git_Fixtures: Vec::new(),

			Git_Index: BBTreeMap::new(),

			Leases: Vec::new(),

			Extension_Root: None,

			Extension_Fixtures: Vec::new(),

			Extension_Snapshots: Vec::new(),

			Observations: BBTreeMap::new(),

			Outcomes: Vec::new(),

			Log_Directory: None,

			Artifacts: BBTreeMap::new(),
		}
	}
}

use bbtree::unsync::BBTreeMap;

use super::Struct;
