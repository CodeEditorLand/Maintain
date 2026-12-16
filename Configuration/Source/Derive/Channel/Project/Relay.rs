//! # Derive::Channel::Project::Relay: a channel forwarded to a DOM event
//!
//! ## What this is
//!
//! One relay pair: the Tauri event a listener receives, and the DOM event it is
//! re-dispatched as.
//!
//! ## Why it exists
//!
//! This is the listener half of a bindback. The emitter side names a variant
//! and the table gives its wire string; this side says which DOM event that
//! string becomes. Without it, a channel looks emitted and unheard.
//!
//! ## What it refuses
//!
//! - A registration: a relay is a forward, not a handler that completes a
//!   request.
//! - A guessed target: the pair is read from the table, not inferred.

use serde::{Deserialize, Serialize};

/// One channel relay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The Tauri event channel.
	pub Source:String,

	/// The DOM event it is forwarded to.
	pub Target:String,
}
