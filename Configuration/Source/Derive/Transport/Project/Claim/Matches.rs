//! # Derive::Transport::Project::Claim::Matches: Whether one claim method names one transport value.
//!
//! ## Contract
//!
//! - `Fn`: whether one claim method names one transport value.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Project::Claim`; the parent module owns
//!   the shared contract.

use crate::Derive::Transport::Project::Name::LastSegment::Fn as LastSegment;
use crate::Derive::Transport::Project::Name::Normalise::Fn as Normalise;

/// Whether one claim method names one transport value.
pub(crate) fn Fn(Claim:&str, Value:&str) -> bool {
	let Claim = Normalise(Claim);

	let Value = Normalise(Value);

	if Claim.is_empty() || Value.is_empty() {
		return false;
	}

	Claim == Value
		|| Claim == LastSegment(&Value)
		|| LastSegment(&Claim) == Value
}
