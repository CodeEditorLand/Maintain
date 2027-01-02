//! # StateAuthority::Constant::Source::ServicesPath: tree-relative paths of the typed Services manifest owner

/// Tree-relative source path of the typed Services manifest barrel; the matrix
/// reads its rows in-process and hashes this file for `SourceDigests`.
pub(crate) const Const: &str =
	::CodegenServices::Services::Constants::ManifestPath::Const;

/// Tree-relative directory of the typed manifest row leaves; the matrix hashes
/// this full tree for `SourceDigests` and fingerprints every leaf change.
pub(crate) const Tree: &str =
	::CodegenServices::Services::Constants::ManifestPath::Tree;
