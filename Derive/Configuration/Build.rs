//! # Derive::Build: emit the Maintain build identity for the derivation leaf
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: captures the build
//!   identity of the Maintain package this leaf belongs to and emits
//!   `LAND_BUILD_IDENTITY` and `LAND_BUILD_IDENTITY_JSON`, so
//!   `Editor::Project::Contract::GeneratorIdentity::Current` records the
//!   producer program's identity exactly as it did before the leaf split.
//! - `MUST` derive the identity through `Identity::Emit::Fn` on the Maintain
//!   package directory (the parent of this crate), so the watch list and the
//!   hashed list are the same list.
//!
//! ## Limits
//!
//! - Does not own the identity derivation; the `Identity` crate owns it.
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
	let mut Directives = Compositional::Build::Build::Struct::New();

	let Maintain = std::env::current_dir()?.join("..");

	Identity::Emit::Fn(&mut Directives, &Maintain)?;

	Directives.Emit()?;

	Ok(())
}
