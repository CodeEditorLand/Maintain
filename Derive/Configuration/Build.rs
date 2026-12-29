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

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let mut Directives = Compositional::Build::Build::Struct::New();

	let Maintain = std::env::current_dir()?.join("..");

	Identity::Emit::Fn(&mut Directives, &Maintain)?;

	Directives.Emit()?;

	Ok(())
}
