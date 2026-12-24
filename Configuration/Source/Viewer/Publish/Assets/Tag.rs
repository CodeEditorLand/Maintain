//! # Viewer::Publish::Assets::Tag: the image tag this repository builds and runs

/// The image tag this repository builds and runs; the compose stack names the
/// same image, so the two paths cannot produce two different ones.
pub(in crate::Viewer::Publish) const Const:&str = "land-console-viewer:local";
