//! # DeriveTransport::Transport::Project::Claim::ClaimNames: The transport-name index effect claims resolve against.
//!
//! ## Contract
//!
//! - `Fn`: the transport-name index effect claims resolve against.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Project::Claim`; the parent
//!   module owns the shared contract.

/// The transport-name index effect claims resolve against.
pub fn Fn(Entries: &[Entry], Channels: &[Channel]) -> BBTreeSet<String> {
	let mut Names: BBTreeSet<String> = BBTreeSet::new();

	for Entry in Entries {
		Add(&mut Names, &Entry.Body.Handler.Wire);

		Add(&mut Names, &Entry.Body.Handler.Function);

		Add(&mut Names, &Entry.Body.Shape.Name);

		if let Some(Claim) = &Entry.Body.EffectClaim {
			Add(&mut Names, &Claim.Method);
		}
	}

	for Channel in Channels {
		Add(&mut Names, Channel.NoticeID.as_str());

		for Method in &Channel.Body.Methods {
			Add(&mut Names, Method);
		}

		for Event in &Channel.Body.Events {
			Add(&mut Names, Event);
		}

		if let Some(Handler) = &Channel.Body.Handler {
			Add(&mut Names, &Handler.Wire);

			Add(&mut Names, &Handler.Function);
		}
	}

	Names
}

use bbtree::unsync::BBTreeSet;
use Common::Transport::Manifest::Entry::{Channel, Entry};

use crate::Transport::Project::Name::Add::Fn as Add;
