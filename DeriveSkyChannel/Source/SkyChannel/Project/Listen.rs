//! # DeriveSkyChannel::SkyChannel::Project::Listen: one Sky listener use
//!
//! ## Contract
//!
//! - `Struct`: one listener use of a `sky://` channel: the wire name and the
//!   repository-relative file that uses it.
//! - `MUST` carry the exact wire name the listener call states or the
//!   `DefineSkyEvents!` table gives the `SkyEvent.<Variant>` reference
//!   (mechanism: `Name` field).
//!
//! ## Limits
//!
//! - Does not distinguish a `listen` registration from a `SkyEvent` reference;
//!   both are listener evidence and the consumer only needs the side.

/// One Sky listener use of a `sky://` channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The `sky://` wire name the use resolves to.
	pub Name:String,

	/// The source file the use was read from.
	pub File:String,
}

use serde::{Deserialize, Serialize};
