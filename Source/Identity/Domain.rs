//! # Identity::Domain: one captured domain and what it can claim
//!
//! ## What this is
//!
//! The pair every domain reduces to: the full hexadecimal digest of what was
//! captured, and the `Coverage` that says how much of the domain that digest
//! actually represents.
//!
//! ## Why it exists
//!
//! Four domains - revision, dependency, composition, configuration - differ in
//! what they read and not in what they report, so one shape keeps them equal in
//! the record. Equality in shape is what lets a reader compare two builds
//! domain by domain and say which one moved, instead of comparing one assembled
//! string and learning nothing.
//!
//! ## What it refuses
//!
//! - A digest under `Unresolved`: a domain that established nothing carries the
//!   empty string, because a digest of nothing is a claim about nothing.
//! - A readable value: the domain states its digest, not the inputs behind it,
//!   so the record stays one size whatever the domain reads.
//! - A prefix: the digest is full width; shortening it is a projection's job.

use serde::{Deserialize, Serialize};

/// One captured domain: its digest and the coverage behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The domain's own digest, full hexadecimal, empty when unresolved.
	pub Digest:String,

	/// What the capture could establish about this domain.
	pub Coverage:super::Coverage::Enum,
}
