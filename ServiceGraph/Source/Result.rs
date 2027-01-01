//! # ServiceGraph::Result: one validation result
//!
//! ## Contract
//!
//! - `ServiceGraphResultRow`: named `Findings`, `Summary` counts, and the reusable `Graph`,
//!   `Analysis`, `Bag` and `Tauri` structures.
//! - `ServiceGraphResultRow` and every reachable row derive `serde::Serialize` and
//!   `serde::Deserialize`: the complete typed value is the lossless codec
//!   `Derivation::ServiceGraph` uses for its optional persistent cache. This
//!   wire shape is the internal typed result, not the report projection.
//!
//! ## Limits
//!
//! - For the human/machine report shape use `Report::JSON::Fn`; the serde form
//!   of this struct is only for exact round-trip of the typed derivation
//!   result. `Summary::ServiceGraphSummaryRow` remains the serializable counts row.

/// One static service-graph validation result.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphResultRow {

	pub Findings: Vec<crate::Model::Finding>,

	pub Summary: crate::Summary::ServiceGraphSummaryRow,

	pub Graph: crate::Graph::ServiceGraphGraphRow,

	pub Analysis: crate::Analysis::ServiceGraphAnalysis,

	pub Bag: crate::Bag::ServiceGraphBag,

	pub Tauri: crate::Tauri::ServiceGraphTauri,
}

// Canonical ServiceGraphServiceGraphResultRow Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphResultRowKind,

	"ServiceGraphServiceGraphResultRow",

	ServiceGraphResultRow,

	Columns = ["Findings", "Summary", "Graph", "Analysis", "Bag", "Tauri"]
);

/// Canonical Container row for one ServiceGraphResultRow.
pub type ServiceGraphResultRowContainer =
	Carrier::Row<ServiceGraphResultRowKind>;

impl ServiceGraphResultRow {

	/// Wraps this ServiceGraphResultRow row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphResultRowContainer {
		ServiceGraphResultRowContainer::From_Body(
			String::from("ServiceGraphServiceGraphResultRow"),

			self.clone(),
		)
	}
}
