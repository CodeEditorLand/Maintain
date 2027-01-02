//! # StateAuthority::Constant::Source::ServicesPath: tree-relative path of the typed Services manifest owner

/// Tree-relative source path of the typed Services manifest owner; the matrix
/// reads its rows in-process and hashes this source for `SourceDigests`.
pub(crate) const Const: &str =
	::CodegenServices::Services::Constants::ManifestPath::Const;
