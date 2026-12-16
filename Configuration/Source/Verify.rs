//! # Verify: compare what a derivation produced with what it produced before
//!
//! ## What this is
//!
//! The gate that turns "same inputs, same bytes" from a claim into a
//! measurement. Two trees, compared byte for byte; a divergence names the path
//! and both digests.
//!
//! ## Why it exists
//!
//! Every other property rests on the derivation being a function: substitution,
//! provenance, quarantine, the Plan as a lockfile. If two runs differ, those
//! are measuring noise. So the comparison is a verb, and its report is a
//! receipt.
//!
//! ## What it refuses
//!
//! - A digest as the equality test: bytes are compared directly, because a hash
//!   collision would report "identical" for two different trees.
//! - A missing tree treated as empty: an absent root is a refusal, not a
//!   divergence - otherwise deleting the output would pass the gate.

use std::fmt;

pub mod Replay;

/// What stopped a comparison from being a measurement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
	/// A root that does not exist, so there is nothing to compare.
	Missing(String),

	/// A read that failed; the comparison would be partial.
	Read(String),
}

impl fmt::Display for Fault {
	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Missing(At) => write!(Form, "tree absent: `{At}`"),

			Fault::Read(Why) => write!(Form, "read failed: {Why}"),
		}
	}
}

/// Compare two trees and report the first divergences.
pub fn Fn(
	A:&std::path::Path,

	B:&std::path::Path,
) -> Result<Replay::Report, Fault> {
	Replay::Fn(A, B)
}
