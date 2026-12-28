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
	Channel:BBTreeSet<String>,

	Claims:Vec<Claim::Struct>,

	Routes:BBTreeSet<String>,
) -> Struct {

	Struct { Channel, Claims, Routes }
}

use bbtree::unsync::BBTreeSet;

use crate::Derive::Relay::{Check::Vocabulary::Struct, Record::Claim};
