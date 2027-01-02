//! # CodegenServices::Services::Constants::ManifestPath: the typed manifest owner paths
//!
//! ## Contract
//!
//! - `Const`: tree-relative source path of the typed Services manifest barrel
//!   (`Record::Manifest`), whose module declarations root the manifest rows.
//! - `Tree`: tree-relative directory of the typed manifest row leaves
//!   (`Record::Manifest/`); the StateAuthority derivation names both the barrel
//!   and this tree as manifest inputs and hashes the file plus the full tree
//!   into `SourceDigests`.

/// The typed Services manifest barrel path.
pub const Const: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs";

/// The typed Services manifest row-leaf tree directory.
pub const Tree: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Manifest";
