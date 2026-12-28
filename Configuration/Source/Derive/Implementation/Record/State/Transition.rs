//! # Derive::Implementation::Record::State::Transition: One state-machine transition.
//!
//! ## Contract
//!
//! - `Struct`: One state-machine transition.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// One state-machine transition.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// The source state or `Any`.
	pub From:String,

	/// The event that moves the row.
	pub Event:String,

	/// The destination state (or alternatives).
	pub To:String,

	/// The guard the transition requires.
	pub Guard:String,
}

use serde::{Deserialize, Serialize};
