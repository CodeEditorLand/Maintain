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
//! - `MUST` write the renderer bytes verbatim so the checked-in projections
//!   stay byte-identical to the `object-ownership` validator (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance lines).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical ownership-row material, renderer
//!   identity and producer before rendering; a hit whose existing output still
//!   has its recorded SHA-256 skips rendering and writing, and a miss renders,
//!   writes verbatim through `Hosted::File::WriteChanged` (or compares on a dry
//!   run) and records the pre-render marker on a real run.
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

	let Rust_At = LandRoot.join(
		"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",
	);

	let TypeScript_At =
		LandRoot.join("Element/Common/TypeScript/Generated/ObjectOwnership.ts");

	let Producer = "Maintain Codegen ObjectOwnership";

	let Material = ::Generator::Codegen::Engine::Emit::Skip::Digest_Rows(
		"object-ownership",
		Rows,
	);

	let mut Changed = ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&Rust_At,
		Producer,
		"Codegen::Generator::ObjectOwnership::RenderRust/1",
		&Material,
		DryRun,
		"object-ownership rust projection",
		|| Common::ObjectOwnership::Render::Rust(),
	)?;

	Changed |= ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&TypeScript_At,
		Producer,
		"Codegen::Generator::ObjectOwnership::RenderTypeScript/1",
		&Material,
		DryRun,
		"object-ownership typescript projection",
		|| Common::ObjectOwnership::Render::TypeScript(),
	)?;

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
			if !std::fs::read_to_string(&LandRoot.join(Registry.Path))
				.map_err(|Error| {
					Enum::Manifest(format!(
						"object-ownership runtime registry {}: {Error}",
						Registry.Path
					))
				})?
				.contains(Registry.Symbol)
			{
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

use ::Generator::Runtime::Error::{Enum, Result::Type};
