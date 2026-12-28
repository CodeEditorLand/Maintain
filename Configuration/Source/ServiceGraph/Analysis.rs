//! # ServiceGraph::Analysis: unused, duplicate and dynamic-only service sets
//!
//! ## Contract
//!
//! - `Struct`: `Unused` zero-dependent services, `DynamicOnly` consumed
//!   services with no static registrant, `DuplicateIDs`, `DuplicateSymbols` and
//!   `MultiRegistrant` groups.
//!
//! ## Limits
//!
//! - Plain projection of `AnalyzeWorkbenchGraph::Fn`; no policy decision.

/// Derived unused, duplicate and dynamic-only service sets.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	pub Unused:Vec<crate::ServiceGraph::Model::UnusedService>,

	pub DynamicOnly:Vec<crate::ServiceGraph::Model::DynamicOnlyService>,

	pub DuplicateIDs:Vec<crate::ServiceGraph::Model::Duplicate>,

	pub DuplicateSymbols:Vec<crate::ServiceGraph::Model::Duplicate>,

	pub MultiRegistrant:Vec<crate::ServiceGraph::Model::MultiRegistrant>,
}
