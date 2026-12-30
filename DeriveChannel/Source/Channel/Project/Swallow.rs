//! # DeriveChannel::Channel::Project::Swallow: one channel swallow policy row
//!
//! ## Contract
//!
//! - `Struct`: one `(Channel, Kind, Owner)` provider policy row: the channel or
//!   channel prefix the renderer swallows, the provider kind (`Native` or
//!   `Discard`) and the Element or service that serves it.
//! - `MUST` keep all three strings verbatim from the `Route::Swallow` table
//!   (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not map the row to a store provider; `DeriveChannel::Provider` owns that
//!   projection.

/// One channel swallow policy row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The channel or channel prefix the renderer swallows.
	pub Channel:String,

	/// The provider kind (`Native` or `Discard`).
	pub Kind:String,

	/// The Element or service that serves the channel.
	pub Owner:String,
}

use serde::{Deserialize, Serialize};
