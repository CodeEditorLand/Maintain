//! # ServiceGraph::Result: one validation result
//!
//! ## Contract
//!
//! - `Struct`: named `Findings`, `Summary` counts, and the reusable `Graph`,
//!   `Analysis`, `Bag` and `Tauri` structures.
//! - `Struct` and every reachable row derive `serde::Serialize` and
//!   `serde::Deserialize`: the complete typed value is the lossless codec
//!   `Derivation::ServiceGraph` uses for its optional persistent cache. This
//!   wire shape is the internal typed result, not the report projection.
//!
//! ## Limits
//!
//! - For the human/machine report shape use `Report::JSON::Fn`; the serde form
//!   of this struct is only for exact round-trip of the typed derivation
//!   result. `Summary::Struct` remains the serializable counts row.

/// One static service-graph validation result.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	pub Findings:Vec<crate::ServiceGraph::Model::Finding>,

	pub Summary:crate::ServiceGraph::Summary::Struct,

	pub Graph:crate::ServiceGraph::Graph::Struct,

	pub Analysis:crate::ServiceGraph::Analysis::Struct,

	pub Bag:crate::ServiceGraph::Bag::Struct,

	pub Tauri:crate::ServiceGraph::Tauri::Struct,
}
