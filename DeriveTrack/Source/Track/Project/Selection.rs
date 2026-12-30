//! # DeriveTrack::Track::Project::Selection: the disagreement, per domain
//!
//! ## Contract
//!
//! - `Struct`: for one domain, `Claimed` exact methods, `Implemented`
//!   operations, `Unimplemented` claims with no handler arm, and `Unclaimed`
//!   handlers no predicate form reaches.
//! - `MUST` keep `Unclaimed` computed against every predicate form, not just
//!   the exact claims (mechanism: `Extract::Compare::Accepts::Fn`).
//!
//! ## Limits
//!
//! - Does not decide whether a discrepancy is a defect.
//! - Does not repair or activate an unreachable handler.
//!
//! Because: a claim without a handler is a reachable failure and a handler
//! without a claim is dead code, and neither is visible from either file
//! alone.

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

use serde::{Deserialize, Serialize};
