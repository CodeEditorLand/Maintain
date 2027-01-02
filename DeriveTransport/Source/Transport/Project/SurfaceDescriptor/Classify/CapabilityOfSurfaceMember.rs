//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Classify::CapabilityOfSurfaceMember: the capability of a VSCodeAPI surface member
//!
//! ## Contract
//!
//! - `Fn(Member) -> Option<&'static str>`: the canonical
//!   `FeatureCore::Registry` capability whose name equals the member's leaf or
//!   its `create<Capability>` form; never a hand-maintained per-surface table.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Classify`; the
//!   parent module owns the shared contract.

/// Derive the capability of a `VSCodeAPI/<namespace>/<member>` surface row from
/// the canonical FeatureCore capability names (`create<Capability>` or an exact
/// member name), never from a hand-maintained per-surface table.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Member: &str,
) -> Option<&'static str> {
	let Leaf = Member.rsplit('/').next().unwrap_or(Member);

	let Leaf = Leaf.split('#').next().unwrap_or(Leaf);

	::FeatureCore::Registry::Capability::Capabilities::Fn()
		.iter()
		.find(|Cap| {
			Leaf == Cap.Name || Leaf.strip_prefix("create") == Some(Cap.Name)
		})
		.map(|Cap| Cap.Name)
}
