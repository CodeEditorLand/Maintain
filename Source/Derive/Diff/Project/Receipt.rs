//! # Derive::Diff::Project::Receipt: what the factory pass saw and read
//!
//! ## What this is
//!
//! Two counts for one pass: whether the `linesDiffComputers` declaration was
//! found at all, and how many realizations were read from it.
//!
//! ## Why it exists
//!
//! This extractor once matched neither the export wrapper nor the `satisfies`
//! expression and returned **nothing** while the test that should have caught
//! it asserted four names it never reached. A receipt makes that failure loud:
//! one candidate, zero recognized.
//!
//! ## What it refuses
//!
//! - A verdict: the receipt counts, it does not decide whether a gap matters.
//! - A member count as a candidate: the candidate is the declaration, so a
//!   wrapper regression cannot hide behind an empty member list.

use serde::{Deserialize, Serialize};

/// One pass over one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Declarations named `linesDiffComputers`.
	pub Candidate:u32,

	/// Realizations read from it.
	pub Recognized:u32,

	/// The gap between the declaration existing and anything being read.
	pub Unsupported:u32,
}
