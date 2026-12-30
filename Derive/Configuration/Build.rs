//! # Derive::Build: inert build script for the derivation leaf
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: keeps the leaf's build
//!   script inert.
//! - `MUST NOT` capture or emit `LAND_BUILD_IDENTITY` here: `cargo:rustc-env`
//!   applies only to this crate, no Derive source reads the identity, and
//!   `DeriveEditor::Editor::Project::Contract::GeneratorIdentity::Current` is
//!   compiled in the separate `DeriveEditor` package, so it never receives this
//!   script's environment. Watching the whole Maintain package only reran this
//!   script and changed an unused directive on every Maintain edit.
//!
//! ## Limits
//!
//! - Does not emit identity directives; a package-local consumer must own its
//!   own build script if it needs a compile-time build identity.
//! - Does not decide the package version; Cargo's manifest owns it.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

fn main() -> Result<(), Box<dyn std::error::Error>> {
	Ok(())
}
