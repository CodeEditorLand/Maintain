//! # Test::Codegen::TransportManifest::Support::DescriptorRows: SurfaceDescriptor rows derived from the current model

/// Derive the canonical SurfaceDescriptor rows for the current model.
pub(crate) fn Fn() -> Vec<Common::Notice::SurfaceDescriptor> {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
		&Model, &Root,
	)
	.expect("surface descriptors derive")
}
