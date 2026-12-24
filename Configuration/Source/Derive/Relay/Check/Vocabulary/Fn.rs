//! # Derive::Relay::Check::Vocabulary::Fn: Assemble one vocabulary from its three sources.
//!
//! ## Contract
//!
//! - `Fn`: Assemble one vocabulary from its three sources.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check::Vocabulary`; the parent module owns the shared contract.

/// Assemble one vocabulary from its three sources.
pub fn Fn(
	Channel:BTreeSet<String>,

	Claims:Vec<Claim::Struct>,

	Routes:BTreeSet<String>,
) -> Struct {
	Struct { Channel, Claims, Routes }
}

use std::collections::BTreeSet;

use crate::Derive::Relay::Check::Vocabulary::Struct;


use crate::Derive::Relay::Record::Claim;
