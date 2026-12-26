//! # Derive::Reverse::Sender::Found: Every sender key the extractor found, with its sender files and kinds.
//!
//! ## Contract
//!
//! - `Struct`: every sender key the extractor found, with its sender files and
//!   kinds.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Reverse::Sender`; the parent module owns the shared
//!   contract.

/// Every sender key the extractor found, with its sender files and kinds.
pub struct Struct {

	/// Key to the slash-normalised sender files that witness it.
	pub Keys:BTreeMap<String, Vec<String>>,

	/// Key to the sender kinds (`Notification`/`Request`) seen for it.
	pub Kinds:BTreeMap<String, BTreeSet<String>>,
}

use std::collections::{BTreeMap, BTreeSet};
