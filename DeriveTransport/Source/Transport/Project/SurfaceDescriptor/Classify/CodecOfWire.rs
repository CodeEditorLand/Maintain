//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::CodecOfWire: the codec identity of one transport wire
//!
//! ## Contract
//!
//! - `Fn(Wire) -> &'static str`: `Contract::CrossLanguage` for gRPC native/web,
//!   `Hosted::Boundary` otherwise.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// The codec identity of one transport wire.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Wire: Common::Transport::Manifest::Entry::Wire,
) -> &'static str {
	match Wire {
		Common::Transport::Manifest::Entry::Wire::gRPCNative
		| Common::Transport::Manifest::Entry::Wire::gRPCWeb => {
			"Contract::CrossLanguage"
		},

		_ => "Hosted::Boundary",
	}
}
