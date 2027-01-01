//! # Viewer::Publish::Assets::Dockerfile: the container's Dockerfile source

/// The container's `Dockerfile`: an ordinary file, carried as text.
pub(in crate::Publish) const Const: &str =
	include_str!("../../ConsoleViewer.Dockerfile");
