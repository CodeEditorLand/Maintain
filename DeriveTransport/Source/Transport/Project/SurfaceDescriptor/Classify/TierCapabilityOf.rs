//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::TierCapabilityOf: the route-tier capability governing one IPC wire
//!
//! ## Contract
//!
//! - `Fn(Wire) -> Option<&'static str>`: the
//!   `Common::IPC::Channel::Route::Tier` capability whose prefix governs the
//!   wire (exact prefix, else the longest matching prefix for bare camelCase
//!   wires).
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// The tier capability whose Route::Tier prefix governs one IPC wire, if any.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Wire: &str,
) -> Option<&'static str> {
	let Prefix = Wire
		.split(|Each: char| Each == ':' || Each == '.')
		.next()
		.unwrap_or("");

	let Exact = Common::IPC::Channel::Route::Tier
		.iter()
		.find(|(Name, _)| *Name == Prefix)
		.map(|(_, Capability)| *Capability);

	if Exact.is_some() {
		return Exact;
	}

	// Bare camelCase handler wires (`treeView`) carry no separator; match the
	// longest route-tier prefix they start with.
	Common::IPC::Channel::Route::Tier
		.iter()
		.filter(|(Name, _)| !Name.is_empty() && Wire.starts_with(*Name))
		.max_by_key(|(Name, _)| Name.len())
		.map(|(_, Capability)| *Capability)
}
