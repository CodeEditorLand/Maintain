//! # Codegen::Generator::Services::Constants::ManifestPath: the typed manifest owner path
//!
//! ## Contract
//!
//! - `Const`: the tree-relative source path of the typed Services manifest
//!   owner that holds the interface rows; the state-authority derivation
//!   names it as its manifest source and hashes it into `SourceDigests`.

/// The typed Services manifest owner that holds the interface rows.
pub const Const:&str =
	"Element/Maintain/Configuration/Source/Codegen/Generator/Services/Record/Manifest.rs";
