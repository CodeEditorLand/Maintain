//! # Viewer::Publish::Assets::Compose: the compose stack source

/// The compose stack that runs the viewer beside the collector and the UIs.
pub(in crate::Viewer::Publish) const Const:&str =
	include_str!("../../Console.yaml");
