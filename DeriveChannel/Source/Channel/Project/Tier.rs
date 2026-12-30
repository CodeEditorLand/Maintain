//! # DeriveChannel::Channel::Project::Tier: one route prefix and its tier capability
//!
//! ## Contract
//!
//! - `Struct`: one `(Prefix, Capability)` route tier row: the Mountain wire
//!   prefix and the tier capability (`Tier<Capability>`) that governs its IPC
//!   family.
//! - `MUST` keep both strings verbatim from the `Route::Tier` table (mechanism:
//!   plain `String` fields).
//!
//! ## Limits
//!
//! - Does not resolve the capability to a tier value; `TierOf` in Wind owns
//!   that resolution.

/// One route prefix and its tier capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The route prefix the Mountain dispatcher gates on.
	pub Prefix:String,

	/// The tier capability name (`Auth`, `Debug`, ...).
	pub Capability:String,
}

use serde::{Deserialize, Serialize};
