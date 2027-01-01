//! # ServiceGraph::Analysis: unused, duplicate and dynamic-only service sets
//!
//! ## Contract
//!
//! - `ServiceGraphAnalysis`: `Unused` zero-dependent services, `DynamicOnly` consumed
//!   services with no static registrant, `DuplicateIDs`, `DuplicateSymbols` and
//!   `MultiRegistrant` groups.
//!
//! ## Limits
//!
//! - Plain projection of `AnalyzeWorkbenchGraph::Fn`; no policy decision.

/// Derived unused, duplicate and dynamic-only service sets.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ServiceGraphAnalysis {

	pub Unused: Vec<crate::Model::UnusedService>,

	pub DynamicOnly: Vec<crate::Model::DynamicOnlyService>,

	pub DuplicateIDs: Vec<crate::Model::Duplicate>,

	pub DuplicateSymbols: Vec<crate::Model::Duplicate>,

	pub MultiRegistrant: Vec<crate::Model::MultiRegistrant>,
}

// Canonical ServiceGraphServiceGraphAnalysis Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphAnalysisKind,

	"ServiceGraphServiceGraphAnalysis",

	ServiceGraphAnalysis,

	Columns = [
		"Unused",

		"DynamicOnly",

		"DuplicateIDs",

		"DuplicateSymbols",

		"MultiRegistrant"
	]
);

/// Canonical Container row for one ServiceGraphAnalysis.
pub type ServiceGraphAnalysisContainer = Carrier::Row<ServiceGraphAnalysisKind>;

impl ServiceGraphAnalysis {

	/// Wraps this ServiceGraphAnalysis row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphAnalysisContainer {
		ServiceGraphAnalysisContainer::From_Body(
			String::from("ServiceGraphServiceGraphAnalysis"),

			self.clone(),
		)
	}
}
