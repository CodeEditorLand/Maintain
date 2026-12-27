//! # ServiceGraph::Result: one validation result
//!
//! ## Contract
//!
//! - `Struct`: named `Findings`, `Summary` counts, and the reusable `Graph`,
//!   `Analysis`, `Bag` and `Tauri` structures.
//!
//! ## Limits
//!
//! - Not itself serde-serializable (the graph holds maps); use
//!   `Report::Json::Fn` for the report shape and `Summary::Struct` for the
//!   serializable counts.

/// One static service-graph validation result.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Findings:Vec<crate::ServiceGraph::Model::Finding>,

	pub Summary:crate::ServiceGraph::Summary::Struct,

	pub Graph:crate::ServiceGraph::Graph::Struct,

	pub Analysis:crate::ServiceGraph::Analysis::Struct,

	pub Bag:crate::ServiceGraph::Bag::Struct,

	pub Tauri:crate::ServiceGraph::Tauri::Struct,
}
