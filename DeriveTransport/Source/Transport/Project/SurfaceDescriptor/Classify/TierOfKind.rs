//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::TierOfKind: the build tier of one surface kind
//!
//! ## Contract
//!
//! - `Fn(Surface_Kind) -> &'static str`: `Stock` for `MainThreadProtocol`,
//!   `Node` for `ExtensionAPI`, `Mountain` otherwise.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// The build tier of one surface kind.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Surface_Kind: Kind::Enum,
) -> &'static str {
	match Surface_Kind {
		Kind::Enum::MainThreadProtocol => "Stock",

		Kind::Enum::ExtensionAPI => "Node",

		_ => "Mountain",
	}
}

use Common::Surface::Kind;
