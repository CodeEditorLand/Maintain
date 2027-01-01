//! # DeriveTransport::Transport::Project::Claim::ClaimMatches: Whether one claim method resolves against the transport-name index.
//!
//! ## Contract
//!
//! - `Fn`: whether one claim method resolves against the transport-name index.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::Claim`; the parent
//!   module owns the shared contract.

/// Whether one claim method resolves against the transport-name index.
pub fn Fn(Method: &str, Names: &BBTreeSet<String>) -> bool {
	let Normal = Normalise(Method);

	if Normal.is_empty() {
		return false;
	}

	if Names.contains(&Normal) {
		return true;
	}

	Names.contains(LastSegment(&Normal))
}

use bbtree::unsync::BBTreeSet;

use crate::Transport::Project::Name::{
	LastSegment::Fn as LastSegment,
	Normalise::Fn as Normalise,
};
