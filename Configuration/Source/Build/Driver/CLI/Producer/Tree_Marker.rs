//! # Build::Driver::CLI::Producer::Tree_Marker: the Rest/Tree reuse marker path

/// The Rest/Tree reuse marker, relative to the Land root.
pub(crate) const Relative: &str = "Element/Rest/Target/.LandRestProduct";

/// The Rest/Tree reuse marker under `Root`.
pub(crate) fn Fn(Root: &std::path::Path) -> std::path::PathBuf {
	Root.join(Relative)
}
