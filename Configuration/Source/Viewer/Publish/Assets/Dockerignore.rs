//! # Viewer::Publish::Assets::Dockerignore: the container's ignore file source

/// The container's ignore file.
pub(in crate::Viewer::Publish) const Const:&str =
	include_str!("../../Dockerignore");
