//! # DeriveChannel::Channel::Project::Alias: one channel whose wire prefix differs
//!
//! ## Contract
//!
//! - `Struct`: one `(Channel, Prefix)` route alias: the channel id the renderer
//!   asks for and the Mountain wire prefix that serves it.
//! - `MUST` keep both strings verbatim from the `Route::Alias` table
//!   (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not resolve the prefix to a concrete wire; `ChannelRoute` in Wind
//!   owns that resolution.

/// One channel-to-wire-prefix alias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The channel id the renderer names.
	pub Channel:String,

	/// The Mountain wire prefix that serves the channel.
	pub Prefix:String,
}

use serde::{Deserialize, Serialize};
