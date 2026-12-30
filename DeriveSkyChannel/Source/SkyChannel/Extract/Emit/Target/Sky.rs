//! # Derive::SkyChannel::Extract::Emit::Target::Sky: Whether the target can name a `sky://` channel.
//!
//! ## Contract
//!
//! - `Method `Sky``: whether the target can name a `sky://` channel.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Target`; the parent module
//!   owns the shared contract.

use crate::SkyChannel::Extract::Emit::Target::Enum;

impl Enum {
	/// Whether the target can name a `sky://` channel.
	pub fn Sky(&self) -> bool {
		match self {
			Enum::Wire(Wire) => Wire.starts_with("sky://"),

			Enum::Prefix(Prefix) => {
				Prefix.starts_with("sky://") && Prefix.len() > "sky://".len()
			},

			Enum::Many(Each) => Each.iter().any(Enum::Sky),
		}
	}
}
