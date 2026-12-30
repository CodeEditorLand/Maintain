//! # DeriveSkyChannel::SkyChannel::Project::Emit: one emitter call site
//!
//! ## Contract
//!
//! - `Struct`: one `sky://` provenance row: the channel wire name and the
//!   repository-relative file that emits it, declares its `EVENT` wire or
//!   resolves as a helper caller of an emitting module.
//! - `MUST` carry the exact wire literal from the call argument (mechanism:
//!   `Name` field).
//!
//! ## Limits
//!
//! - Does not carry the enclosing function or the call's position; a consumer
//!   that needs either reads the source again with a span-aware pass.

/// One emitter call site for a `sky://` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The `sky://` wire literal the call passes.
	pub Name:String,

	/// The source file the call site was read from.
	pub File:String,
}

use serde::{Deserialize, Serialize};
