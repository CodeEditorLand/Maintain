//! # CodegenSync::Sync::Registry::ChannelEvent::Row: one derived bridge row
//!
//! ## Contract
//!
//! - `ChannelEventRowRow`: one derived bridge row.

/// One derived bridge row.
pub struct ChannelEventRowRow {
	/// The Wind channel name.
	pub Channel: String,

	/// The channel event method name.
	pub Event: String,

	/// The `SkyEvent::Enum` variant.
	pub Variant: String,

	/// The resolved `sky://` wire name.
	pub Wire: String,
}
