//! # CodegenObjectOwnership::ObjectOwnership: project the per-object ownership family contract to Rust and TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the ownership and
//!   provider-registration family rows from the versioned upstream facts
//!   (`Store::Upstream::VSCodeProtocol`/`VSCodeAPI`/`FactSnapshot`) through
//!   `Families::Fn`, emit the generated family table projections, validate the
//!   derived `Common::ObjectOwnership` rows, verify every runtime registry path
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
//!   `Hosted::File::Writes::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance lines).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Verbatim`/`Emit::Skip::Begin` with the canonical
//!   ownership-row material, renderer identity and producer before rendering; a
//!   hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, missed projections render concurrently on the bounded ordered
//!   pool, then write verbatim through `Hosted::File::Writes::WriteChanged` in
//!   declaration order (or compare on a dry run) and record their pre-render
//!   markers on a real run.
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
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Derived =
		Families::Fn(&Store_Path).map_err(RuntimeErrorEnum::Manifest)?;

	let Rows: &[Common::ObjectOwnership::Row::Row] = &Derived.Ownership;

	Common::ObjectOwnership::Validate::Table(Rows).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("object-ownership table: {Cause}"))
	})?;

	Verify_Runtime_Registries(LandRoot, Rows)?;

	let Tables_Changed = Families::Emit(LandRoot, &Derived, DryRun)
		.map_err(RuntimeErrorEnum::Manifest)?;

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

	let Emitted = ::CodegenOutput::Output::Batch::Verbatim(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Verbatim_Job {
				At: Rust_At,
				Producer,
				Renderer: "Codegen::Generator::ObjectOwnership::RenderRust/1",
				Material: Material.clone(),
				Label: "object-ownership rust projection",
				Render: Box::new(|| Common::ObjectOwnership::Render::Rust()),
			},
			::CodegenOutput::Output::Batch::Verbatim_Job {
				At: TypeScript_At,
				Producer,
				Renderer: "Codegen::Generator::ObjectOwnership::RenderTypeScript/1",
				Material,
				Label: "object-ownership typescript projection",
				Render: Box::new(|| {
					Common::ObjectOwnership::Render::TypeScript()
				}),
			},
		],
	)?;

	Ok(Emitted || Tables_Changed)
}

/// Verifies every runtime registry named by the table exists and contains its
/// declared symbol.
pub fn Verify_Runtime_Registries(
	LandRoot: &Path,

	Rows: &[Common::ObjectOwnership::Row::Row],
) -> ErrorResultType<()> {
	for Row in Rows {
		for Registry in Row.Runtime_Registries {
			let At = LandRoot.join(Registry.Path);

			let Handle = std::fs::File::open(&At).map_err(|Error| {
				RuntimeErrorEnum::Manifest(format!(
					"object-ownership runtime registry {}: {Error}",
					Registry.Path
				))
			})?;

			let mut Found = false;

			for Line in std::io::BufReader::new(Handle).lines() {
				let Line = Line.map_err(|Error| {
					RuntimeErrorEnum::Manifest(format!(
						"object-ownership runtime registry {}: {Error}",
						Registry.Path
					))
				})?;

				if Line.contains(Registry.Symbol) {
					Found = true;
				}
			}

			if !Found {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"object-ownership runtime registry {} does not contain symbol `{}`",
					Registry.Path, Registry.Symbol
				)));
			}
		}
	}

	Ok(())
}

#[path = "ObjectOwnership/Families.rs"]
mod Families;

use std::{io::BufRead, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
