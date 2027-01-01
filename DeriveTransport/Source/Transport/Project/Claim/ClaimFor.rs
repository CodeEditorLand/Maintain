//! # DeriveTransport::Transport::Project::Claim::ClaimFor: The first sorted claim that matches the entry's handler wire or shape name.
//!
//! ## Contract
//!
//! - `Fn`: the first sorted claim that matches the entry's handler wire or
//!   shape name.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::Claim`; the parent module owns
//!   the shared contract.

/// The first sorted claim that matches the entry's handler wire or shape name.
pub fn Fn(
	Entry:&Entry,

	Claims:&[(String, String, String)],
) -> Option<EffectClaimRef> {

	for (Domain, Method, _) in Claims {
		if Matches(Method, &Entry.Body.Handler.Wire)

			|| Matches(Method, &Entry.Body.Shape.Name)

		{
			return Some(EffectClaimRef::New(Domain.clone(), Method.clone()));
		}
	}

	None
}

use Common::Transport::Manifest::Entry::{EffectClaimRef, Entry};

use crate::Transport::Project::Claim::Matches::Fn as Matches;
