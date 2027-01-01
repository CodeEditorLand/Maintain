//! # ServiceGraph::ProfileResult: prune candidates and disabled impact for a profile
//!
//! ## Contract
//!
//! - `ServiceGraphProfileResult`: `reachableSides`, `pruneCandidates` (zero-dependent services
//!   reachable on those sides) and `disabledImpact`; derives
//!   `serde::Serialize`.
//!
//! ## Limits
//!
//! - Candidates are advisory prune inputs, not deletions.

/// One reachable zero-dependent service candidate.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PruneCandidate {

	pub id: String,

	pub module: String,

	pub side: String,

	pub registrations: Vec<crate::Model::UnusedRegistration>,
}

/// Profile reachability result.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ServiceGraphProfileResult {

	pub reachableSides: Vec<String>,

	pub pruneCandidates: Vec<PruneCandidate>,

	pub disabledImpact:
		Vec<crate::DisabledImpactEntry::ServiceGraphDisabledImpactEntry>,
}

/// Validates one PruneCandidate row: id is required.
pub fn Validate_PruneCandidate(Body: &PruneCandidate) -> Result<(), String> {

	if Body.id.trim().is_empty() {
		return Err(String::from("ServiceGraphPruneCandidate: id is required"));
	}

	Ok(())
}

// Canonical ServiceGraphPruneCandidate Container kind (`Body =
// PruneCandidate`).
Carrier::Define_Container_Kind!(
	PruneCandidateKind,

	"ServiceGraphPruneCandidate",

	PruneCandidate,

	Columns = ["id", "module", "side", "registrations"],

	Validate = Validate_PruneCandidate
);

/// Canonical Container row for one PruneCandidate.
pub type PruneCandidateContainer = Carrier::Row<PruneCandidateKind>;

impl PruneCandidate {

	/// Wraps this PruneCandidate row as one canonical Container row.
	pub fn As_Container(&self) -> PruneCandidateContainer {
		PruneCandidateContainer::From_Body(
			format!("ServiceGraphPruneCandidate:{}", self.id),

			self.clone(),
		)
	}
}

// Canonical ServiceGraphServiceGraphProfileResult Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	ServiceGraphProfileResultKind,

	"ServiceGraphServiceGraphProfileResult",

	ServiceGraphProfileResult,

	Columns = ["reachableSides", "pruneCandidates", "disabledImpact"]
);

/// Canonical Container row for one ServiceGraphProfileResult.
pub type ServiceGraphProfileResultContainer =
	Carrier::Row<ServiceGraphProfileResultKind>;

impl ServiceGraphProfileResult {

	/// Wraps this ServiceGraphProfileResult row as one canonical Container row.
	pub fn As_Container(&self) -> ServiceGraphProfileResultContainer {
		ServiceGraphProfileResultContainer::From_Body(
			String::from("ServiceGraphServiceGraphProfileResult"),

			self.clone(),
		)
	}
}
