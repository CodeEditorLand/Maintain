//! # Codegen::Generator::ObjectOwnership: project the per-object ownership family contract to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: validate
//!   `Common::ObjectOwnership::Table::Rows`, verify every runtime registry path
//!   and symbol named by each row exists under `LandRoot`, render the typed
//!   Rust projection
//!   `Element/Common/Configuration/Source/Generated/ObjectOwnership.rs` and the
//!   typed TypeScript projection
//!   `Element/Common/TypeScript/Generated/ObjectOwnership.ts`, write each only
//!   when its bytes differ and `DryRun` is false, and return whether any file
//!   changed.
//! - `MUST` derive every output from `Common::ObjectOwnership::Render` (the
//!   single renderer shared with the `object-ownership` validator) and verify
//!   the runtime registries named by the authored table.
//! - Refuses an invalid table, an absent runtime registry path or symbol, or a
//!   write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not create runtime registries or migrate consumers; it verifies the
//!   registries named by the contract exist and contain their declared symbol.
//! - The runtime ownership ledger lives in
//!   `Hosted::Object::Registry::Registry`; the TypeScript runtime mirror is
//!   `Element/Common/TypeScript/Function/ObjectOwnershipRegistry.ts`.

/// Emit the Rust and TypeScript per-object ownership projections.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let Rows = Common::ObjectOwnership::Table::Rows;

	Common::ObjectOwnership::Validate::Table(Rows).map_err(|Cause| {
		Enum::Manifest(format!("object-ownership table: {Cause}"))
	})?;

	Verify_Runtime_Registries(LandRoot, Rows)?;

	let RustText = Common::ObjectOwnership::Render::Rust();

	let TypeScriptText = Common::ObjectOwnership::Render::TypeScript();

	let Producer = "Maintain Codegen ObjectOwnership";

	let RustPath =
		"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs";

	let TypeScriptPath =
		"Element/Common/TypeScript/Generated/ObjectOwnership.ts";

	let mut Changed = Emit::Write::Fn(
		&LandRoot.join(RustPath),

		&RustText,

		Producer,

		DryRun,

		None,
	)?
	.Changed;

	Changed |= Emit::Write::Fn(
		&LandRoot.join(TypeScriptPath),

		&TypeScriptText,

		Producer,

		DryRun,

		None,
	)?
	.Changed;

	Ok(Changed)
}

/// Verifies every runtime registry named by the table exists and contains its
/// declared symbol.
pub fn Verify_Runtime_Registries(
	LandRoot:&Path,

	Rows:&[Common::ObjectOwnership::Row::Row],
) -> Type<()> {

	for Row in Rows {
		for Registry in Row.Runtime_Registries {
			let At = LandRoot.join(Registry.Path);

			let Text = std::fs::read_to_string(&At).map_err(|Error| {
				Enum::Manifest(format!(
					"object-ownership runtime registry {}: {Error}",

					Registry.Path
				))
			})?;

			if !Text.contains(Registry.Symbol) {
				return Err(Enum::Manifest(format!(
					"object-ownership runtime registry {} does not contain symbol `{}`",

					Registry.Path, Registry.Symbol
				)));
			}
		}
	}

	Ok(())
}

use std::path::Path;

use crate::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};
