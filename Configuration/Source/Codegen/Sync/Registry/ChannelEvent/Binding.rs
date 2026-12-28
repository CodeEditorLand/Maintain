//! # Codegen::Sync::Registry::ChannelEvent::Binding: one authored channel-event binding
//!
//! ## Contract
//!
//! - `Struct`: one authored channel-event binding; the wire is resolved from
//!   `SkyEvent.rs`.

/// One authored channel-event binding; the wire is resolved from `SkyEvent.rs`.
pub(super) struct Struct {

	/// The Wind channel name the renderer service subscribes on.
	pub(super) Channel:&'static str,

	/// The channel event method name.
	pub(super) Event:&'static str,

	/// The `SkyEvent::Enum` variant emitted by Mountain.
	pub(super) Variant:&'static str,
}
