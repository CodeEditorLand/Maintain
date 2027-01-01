//! # Resolve::Fn: rank the node-side services by how little depends on them
//!
//! ## Contract
//!
//! - `Fn(Path:&Path) -> Result<Vec<Candidate::ResolveCandidate>,
//!   Fault::ResolveFaultEnum>`: returns the `Side == "node"` services sorted by
//!   `Dependents` then `ID`.
//! - `MUST NOT` include a side other than `node` (mechanism: `filter` on `Side
//!   == "node"`).
//! - Refuses any `Fault::ResolveFaultEnum` from `Load::Fn`.
//!
//! ## Limits
//!
//! - Does not deduplicate candidates by `ID`.
//! - Does not include `browser` or unknown-side services.

/// Rank the node-side services by how little depends on them.
///
/// # Errors
///
/// Returns any `Fault::ResolveFaultEnum` from `Load::Fn`.
pub fn Fn(
	Path: &Path,
) -> Result<Vec<Candidate::ResolveCandidate>, Fault::ResolveFaultEnum> {
	let Fact = super::Load::Fn(Path)?;

	let mut Out: Vec<Candidate::ResolveCandidate> = Fact
		.Services
		.into_iter()
		.filter(|Each| Each.Side == "node")
		.map(|Each| {
			Candidate::ResolveCandidate {
				Dependents: Each.Dependents,

				ID: Each.ID,

				Module: Each.Module,

				Symbol: Each.Symbol,
			}
		})
		.collect();

	// Fewest dependents first: a substitution needs least of the rest to
	// change.
	Out.sort_by(|A, B| {
		A.Dependents.cmp(&B.Dependents).then_with(|| A.ID.cmp(&B.ID))
	});

	Ok(Out)
}

use std::path::Path;

use super::{Candidate, Fault};
