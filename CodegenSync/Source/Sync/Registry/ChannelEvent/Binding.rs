//! # CodegenSync::Sync::Registry::ChannelEvent::Binding: one authored channel-event binding
//!
//! ## Contract
//!
//! - `ChannelEventBinding`: one authored channel-event binding; the wire is
//!   resolved from `SkyEvent.rs`.

/// One authored channel-event binding; the wire is resolved from `SkyEvent.rs`.
pub struct ChannelEventBinding {
	/// The Wind channel name the renderer service subscribes on.
	pub Channel: &'static str,

	/// The channel event method name.
	pub Event: &'static str,

	/// The `SkyEvent::Enum` variant emitted by Mountain.
	pub Variant: &'static str,
}
