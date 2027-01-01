//! # Manifest::Cargo::Scan::Sections: The section headers whose entries are dependency declarations.
//!
//! ## Contract
//!
//! - `Const`: The section headers whose entries are dependency declarations.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The section headers whose entries are dependency declarations.
pub const Const:[&str; 5] = [
	"workspace.dependencies",

	"dependencies",

	"dev-dependencies",

	"build-dependencies",

	"patch.crates-io",
];
