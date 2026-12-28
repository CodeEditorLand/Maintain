//! # Derive::Relay::Source::MainContext: The generated MainThreadProtocol method index.
//!
//! ## Contract
//!
//! - `Struct`: The generated MainThreadProtocol method index.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Source`; the parent module owns the shared
//!   contract.

/// The generated MainThreadProtocol method index.
pub struct Struct {

	/// Each generated shape that declares `$` methods and its declared `$`
	/// methods.
	pub Shapes:BBTreeMap<String, BBTreeSet<String>>,

	/// The number of non-legacy `MainThreadMethodTable` rows read.
	pub Methods:usize,
}

#[path = "MainContext/Fn.rs"]
pub mod Fn;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
