//! # DeriveSkyChannel::SkyChannel::Project::Channel: one channel and its two sides
//!
//! ## Contract
//!
//! - `Struct`: one `sky://` channel, the files whose emit or resolved helper
//!   call names it, and whether Sky has a listener for it.
//! - `MUST` keep the emitter files in scan order and allow a file to appear
//!   once per call site (mechanism: `Vec`).
//!
//! ## Limits
//!
//! - Does not prove an emitter actually runs in the selected entry; a call site
//!   is syntactic evidence only.

/// One `sky://` channel and the sides that use it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The `sky://` channel address.
	pub Name:String,

	/// The Mountain or Vine files that emit the channel.
	pub EmittedFrom:Vec<String>,

	/// Whether Sky has a listener for the channel.
	pub ListenedFromSky:bool,

	/// The generated DOM mirror `cel:*` event name, or empty when none.
	pub DomMirror:String,
}

use serde::{Deserialize, Serialize};
