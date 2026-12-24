//! # Derive::Transport::Project::Name::Add: Index one value under its full, last-segment and `$`-tail spellings.
//!
//! ## Contract
//!
//! - `Fn`: index one value under its full, last-segment and `$`-tail
//!   spellings.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Project::Name`; the parent module owns the
//!   shared contract.

/// Index one value under its full, last-segment and `$`-tail spellings.
pub(crate) fn Fn(Names:&mut BTreeSet<String>, Value:&str) {
	let Normal = Normalise(Value);

	if Normal.is_empty() {
		return;
	}

	Names.insert(Normal.clone());

	let Segment = LastSegment(&Normal);

	if !Segment.is_empty() {
		Names.insert(Segment.to_string());
	}

	if let Some((_, Tail)) = Normal.rsplit_once('$') {
		if !Tail.is_empty() {
			Names.insert(Tail.to_string());
		}
	}
}

use std::collections::BTreeSet;

use crate::Derive::Transport::Project::Name::LastSegment::Fn as LastSegment;
use crate::Derive::Transport::Project::Name::Normalise::Fn as Normalise;
