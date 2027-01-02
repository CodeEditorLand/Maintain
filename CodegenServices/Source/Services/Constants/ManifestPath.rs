//! # CodegenServices::Services::Constants::ManifestPath: the typed manifest owner path
//!
//! ## Contract
//!
//! - `Const`: the tree-relative source path of the typed Services manifest
//!   barrel (`Record::Manifest`) whose leaves hold the interface rows; the
//!   state-authority derivation names it as its manifest source and hashes the
//!   barrel file into `SourceDigests`.

/// The typed Services manifest barrel whose leaves hold the interface rows.
pub const Const: &str =
	"Element/Maintain/CodegenServices/Source/Services/Record/Manifest.rs";
