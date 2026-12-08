//! # Derive::Track::Project::Selection: the disagreement, per domain
//!
//! ## What this is
//!
//! For one domain: what its predicate claims exactly, what its handler
//! implements, which claims have no handler, and which handlers no claim
//! reaches.
//!
//! ## Why it exists
//!
//! The dispatcher returns an error when a predicate matches and the handler does
//! not - so a claim without a handler is a reachable failure, and a handler
//! without a claim is dead code. Both are findings, and neither is visible from
//! either file alone.
//!
//! ## What it refuses
//!
//! - A verdict: the record states the discrepancy; whether it is a defect is a
//!   separate decision.
//! - A repair: an unreachable handler is reported, never activated.

use serde::{Deserialize, Serialize};

/// One domain's claimed and implemented sets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The domain's module name.
	pub Domain:String,

	/// The exact methods its predicate claims.
	pub Claimed:Vec<String>,

	/// The operations its handler implements.
	pub Implemented:Vec<String>,

	/// Claimed exactly, but with no handler arm.
	pub Unimplemented:Vec<String>,

	/// Implemented, but no predicate form accepts it.
	pub Unclaimed:Vec<String>,
}
