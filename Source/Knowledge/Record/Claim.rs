//! # Knowledge::Record::Claim: what an Element needs before it can run
//!
//! ## What this is
//!
//! One subscription: an Element names the artefact it consumes, by producer and kind,
//! and optionally the variant it belongs to.
//!
//! ## Why it exists
//!
//! A build ordered by a script is ordered by whoever wrote the script. A build ordered
//! by claims is ordered by what each Element actually needs: the round hands an
//! Element its inputs when they exist, and leaves it alone when they do not. Nobody
//! is first, and a cycle becomes visible instead of being hidden behind an order.
//!
//! ## What it refuses
//!
//! - A claim with no producer: an Element that wants "a tree, from anyone" cannot be
//!   delivered to, because delivery is by address.
//! - A claim on itself: an Element consuming its own output is a loop with no input,
//!   and it would be satisfied before it ever ran.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Claim/0";

/// One subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Schema:String,

	/// The Element that needs it.
	pub Element:String,

	/// The Element that must produce it.
	pub From:String,

	/// What kind of artefact it needs: `Tree`, `Pages`, `File`, `Sidecar`.
	pub Kind:String,

	/// The variant it needs it for, or empty when any variant will do.
	pub Variant:String,
}

impl Type {
	/// The store key: one claim per consumer, producer and kind.
	pub fn Key(&self) -> String {
		format!("{}/{}/{}", self.Element, self.From, self.Kind)
	}
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
