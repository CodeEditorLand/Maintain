//! # Derive::Relay::Check::Vocabulary: Channel wires, effect claims and explicit route keys.
//!
//! ## Contract
//!
//! - `Struct`: Channel wires, effect claims and explicit route keys.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Check`; the parent module owns the shared contract.

use std::collections::BTreeSet;


use crate::Derive::Relay::Record::Claim;

/// Channel wires, effect claims and explicit route keys.
pub struct Struct {
	/// Wires declared by Common's `DefineChannels!`.
	pub Channel:BTreeSet<String>,

	/// Claims declared by Mountain's generated `EffectClaims::Rows`.
	pub Claims:Vec<Claim::Struct>,

	/// Literal keys declared by Mountain's explicit `Routes` static.
	pub Routes:BTreeSet<String>,
}

pub mod Fn;

pub mod Resolve;
