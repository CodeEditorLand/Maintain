//! # Derive::Relay::Source::MainContext: The generated MainContext method index.
//!
//! ## Contract
//!
//! - `Struct`: The generated MainContext method index.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared contract.

use std::collections::{BTreeMap, BTreeSet};


/// The generated MainContext method index.
pub struct Struct {
	/// Each generated shape and its declared `$` methods (empty when the
	/// shape declares none).
	pub Shapes:BTreeMap<String, BTreeSet<String>>,

	/// The number of `MAIN_CONTEXT_METHODS` rows read.
	pub Methods:usize,
}

pub mod Extractor;

pub mod Fn;

pub mod ObjectString;
