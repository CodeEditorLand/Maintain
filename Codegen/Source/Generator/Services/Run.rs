//! # Codegen::Generator::Services::Run: emit the Sky bridge Services declarations and the typed service registry
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: load the typed manifest
//!   and facts, validate the manifest against the fact rows, render, write
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts`, the compact typed
//!   TypeScript keys/reader registry
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.Registry.ts`, the lazy
//!   typed service row table
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.Table.ts` and the typed
//!   Rust registry
//!   `Element/Common/Configuration/Source/Generated/ServiceRegistry.rs` through
//!   `Codegen::Engine::Emit::Write` only when their bytes differ and `DryRun`
//!   is false, and return whether any changed; the shared write stage gates
//!   each changed `.ts` output once at its real path.
//! - `MUST` project every registry row from the same manifest bag keys that
//!   `Check::Validate::Fn` resolves against the Rest facts (mechanism:
//!   `Registry::Rows::Fn`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unresolved fact, an absent fact member or a write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not extract new fact rows from upstream; the typed manifest names the
//!   rows Rest already generated.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.

/// Emit the Sky bridge Services declarations from the typed manifest and
/// the Rest fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the manifest or facts cannot be read, the
/// manifest does not validate, the shared write stage refuses the generated
/// TypeScript, or the target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Manifest = super::Record::Manifest::Fn();

	let (Services, Schemas) = super::Facts::Fn(LandRoot)?;

	super::Check::Validate::Fn(&Manifest, &Services, &Schemas)
		.map_err(Enum::Manifest)?;

	let Rendered = super::Render::Fn(&Manifest)?;

	let RegistryRows =
		super::Registry::Rows::Fn(&Manifest).map_err(Enum::Manifest)?;

	let RegistryTypeScript =
		super::Registry::RenderTypeScript::Fn(&RegistryRows);

	let RegistryTable =
		super::Registry::RenderTypeScript::Table(&RegistryRows);

	let RegistryRust = super::Registry::RenderRust::Fn(&RegistryRows);

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let Emitted = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&TargetPath,
		Rendered.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let RegistryTypeScriptEmitted = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::RegistryTypeScript::Const),
		RegistryTypeScript.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let RegistryTableEmitted = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::RegistryTable::Const),
		RegistryTable.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	let RegistryRustEmitted = ::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::RegistryRust::Const),
		RegistryRust.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	Ok(Emitted.Changed
		|| RegistryTypeScriptEmitted.Changed
		|| RegistryTableEmitted.Changed
		|| RegistryRustEmitted.Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
