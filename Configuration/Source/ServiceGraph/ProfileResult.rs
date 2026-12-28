//! # ServiceGraph::ProfileResult: prune candidates and disabled impact for a profile
//!
//! ## Contract
//!
//! - `Struct`: `reachableSides`, `pruneCandidates` (zero-dependent services
//!   reachable on those sides) and `disabledImpact`; derives
//!   `serde::Serialize`.
//!
//! ## Limits
//!
//! - Candidates are advisory prune inputs, not deletions.

/// One reachable zero-dependent service candidate.
#[derive(Debug, Clone, serde::Serialize)]
pub struct PruneCandidate {

	pub id:String,

	pub module:String,

	pub side:String,

	pub registrations:Vec<crate::ServiceGraph::Model::UnusedRegistration>,
}

/// Profile reachability result.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Struct {

	pub reachableSides:Vec<String>,

	pub pruneCandidates:Vec<PruneCandidate>,

	pub disabledImpact:Vec<crate::ServiceGraph::DisabledImpactEntry::Struct>,
}
