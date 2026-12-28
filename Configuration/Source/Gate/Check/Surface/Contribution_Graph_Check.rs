//! # Gate::Check::Surface::Contribution_Graph_Check: the contribution graph gate
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: locates the Land root through
//!   `Runtime::Root::Fn::Fn` and calls `ContributionGraph::Gate::Check`, which
//!   derives the graph fresh through the shared machine, verifies its
//!   invariants and byte-compares the committed Rust/TS/report/certificate
//!   artifacts.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// Run the contribution graph freshness and invariant gate.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	crate::ContributionGraph::Gate::Check(&LandRoot)
}
