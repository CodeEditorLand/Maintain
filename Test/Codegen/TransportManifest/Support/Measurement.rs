//! # Test::Codegen::TransportManifest::Support::Measurement: SurfaceDescriptor measurement derived from the current model

/// Derive the canonical SurfaceDescriptor rows for the current model and count
/// them through the shared Surface measurement owner; no hand count table.
pub(crate) fn Fn() -> Common::Surface::Measurement::Struct {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(
		&Model, &Root,
	)
	.expect("surface descriptors derive");

	Common::Surface::Measurement::Struct::Count(&Rows)
}
