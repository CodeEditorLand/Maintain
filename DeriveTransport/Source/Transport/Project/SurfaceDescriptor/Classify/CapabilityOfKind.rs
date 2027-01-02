//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::CapabilityOfKind: the capability label of one surface kind
//!
//! ## Contract
//!
//! - `Fn(Surface_Kind) -> &'static str`: the tier capability label of one
//!   surface kind, or empty when unlabelled.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// The capability label of one surface kind.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Surface_Kind: Kind::Enum,
) -> &'static str {
	match Surface_Kind {
		Kind::Enum::MainThreadProtocol => "TierMainThread",

		Kind::Enum::HostBoundaryIPC => "TierIPC",

		Kind::Enum::WorkbenchService => "TierWorkbench",

		Kind::Enum::Effect => "TierEffect",

		Kind::Enum::ExternalProtocol => "TierExternal",

		_ => "",
	}
}

use Common::Surface::Kind;
