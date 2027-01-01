//! # Derive::Relay::Check::Vocabulary::Fn: Assemble one vocabulary from its three sources.
//!
//! ## Contract
//!
//! - `Fn`: Assemble one vocabulary from its three sources.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check::Vocabulary`; the parent module owns the
//!   shared contract.

/// Assemble one vocabulary from its three sources.
pub fn Fn(
	Channel: BBTreeSet<String>,

	Claims: Vec<Claim::RecordClaim>,

	Routes: BBTreeSet<String>,
) -> CheckVocabulary {
	CheckVocabulary { Channel, Claims, Routes }
}

use bbtree::unsync::BBTreeSet;

use crate::Relay::{Check::Vocabulary::CheckVocabulary, Record::Claim};
