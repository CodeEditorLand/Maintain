//! # DeriveTransport::Transport::Project::Claim::Matches: Whether one claim method names one transport value.
//!
//! ## Contract
//!
//! - `Fn`: whether one claim method names one transport value.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::Claim`; the parent
//!   module owns the shared contract.

/// Whether one claim method names one transport value.
pub fn Fn(Claim: &str, Value: &str) -> bool {
	let Claim = Normalise(Claim);

	let Value = Normalise(Value);

	if Claim.is_empty() || Value.is_empty() {
		return false;
	}

	Claim == Value
		|| Claim == LastSegment(&Value)
		|| LastSegment(&Claim) == Value
}

use crate::Transport::Project::Name::{
	LastSegment::Fn as LastSegment,
	Normalise::Fn as Normalise,
};
