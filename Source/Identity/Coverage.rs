//! # Identity::Coverage: how much of a domain the capture established
//!
//! ## What this is
//!
//! Four answers a domain can give about its own completeness, and nothing else:
//! every input the domain claims was observed, some were, none were, or the
//! domain does not apply to this build.
//!
//! ## Why it exists
//!
//! A fingerprint is only as authoritative as the inputs it actually represents,
//! and a build script cannot observe every transitive input - a native linker
//! invocation, a generated source, a compiler argument Cargo never states. The
//! alternative to this type is silence, and silence reads as completeness. A
//! later evaluation policy can then accept `Partial` for a local build and
//! refuse it for a release without the derivation changing at all.
//!
//! ## What it refuses
//!
//! - A percentage: a count of inputs nobody enumerated is a guess with a
//!   decimal point, so the claim stays one of four words.
//! - A default: a domain states its own coverage, and a domain that states
//!   nothing is a missing field rather than a `Complete`.
//! - A fifth word: `Complete` and `Partial` describe observation, `Unresolved`
//!   describes its absence, and `NotApplicable` describes the domain - adding a
//!   synonym would let two spellings mean one thing.

use serde::{Deserialize, Serialize};

/// How much of one domain the capture established.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	/// Every input this domain claims was observed.
	Complete,

	/// Some inputs were observed and others are known to be missing.
	Partial,

	/// Nothing could be established, so the domain carries no digest.
	Unresolved,

	/// The domain does not apply to this build.
	NotApplicable,
}
