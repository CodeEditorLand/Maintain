//! # Manifest::Cargo::Scan::Dependency: Whether entries under `Section` are dependency declarations.
//!
//! ## Contract
//!
//! - `Fn`: Whether entries under `Section` are dependency declarations.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// Whether entries under `Section` are dependency declarations.
pub fn Fn(Section:&str) -> bool {

	crate::Manifest::Cargo::Scan::Sections::Const.contains(&Section)

		|| Section.starts_with("target.")

		|| Section.ends_with(".dependencies")

		|| Section.ends_with(".dev-dependencies")

		|| Section.ends_with(".build-dependencies")
}
