//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::ReplyClass: the response class of a manifest kind
//!
//! ## Contract
//!
//! - `Fn(Kind) -> &'static str`: `Reply` for request/channel-call kinds, `None`
//!   otherwise.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// The response class of a manifest kind.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Kind: Common::Transport::Manifest::Entry::Kind,
) -> &'static str {
	match Kind {
		Common::Transport::Manifest::Entry::Kind::Request
		| Common::Transport::Manifest::Entry::Kind::ChannelCall => "Reply",

		_ => "None",
	}
}
