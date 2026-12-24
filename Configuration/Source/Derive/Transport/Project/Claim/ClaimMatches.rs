//! # Derive::Transport::Project::Claim::ClaimMatches: Whether one claim method resolves against the transport-name index.
//!
//! ## Contract
//!
//! - `Fn`: whether one claim method resolves against the transport-name index.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Project::Claim`; the parent module owns
//!   the shared contract.

use std::collections::BTreeSet;

use crate::Derive::Transport::Project::Name::LastSegment::Fn as LastSegment;
use crate::Derive::Transport::Project::Name::Normalise::Fn as Normalise;

/// Whether one claim method resolves against the transport-name index.
pub fn Fn(Method:&str, Names:&BTreeSet<String>) -> bool {
	let Normal = Normalise(Method);

	if Normal.is_empty() {
		return false;
	}

	if Names.contains(&Normal) {
		return true;
	}

	let Segment = LastSegment(&Normal);

	Names.contains(Segment)
}
