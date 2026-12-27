//! # Derive::Relay::Source::MainContext: The generated MainContext method index.
//!
//! ## Contract
//!
//! - `Struct`: The generated MainContext method index.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared
//!   contract.

/// The generated MainContext method index.
pub struct Struct {
	/// Each generated shape and its declared `$` methods (empty when the
	/// shape declares none).
	pub Shapes:BBTreeMap<String, BBTreeSet<String>>,

	/// The number of `MAIN_CONTEXT_METHODS` rows read.
	pub Methods:usize,
}

#[path = "MainContext/Extractor.rs"]
pub mod Extractor;

#[path = "MainContext/Fn.rs"]
pub mod Fn;

#[path = "MainContext/ObjectString.rs"]
pub mod ObjectString;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
