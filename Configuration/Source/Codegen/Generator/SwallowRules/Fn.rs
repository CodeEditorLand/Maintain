//! # Codegen::Generator::SwallowRules::Fn: emit the Wind SwallowMap rule table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the provider rows
//!   from `Target/Knowledge.redb` when the legacy store exists, otherwise
//!   derive them through `Derive::Provider::Fn` from
//!   `Common::Workbench::IPC::Channel::Route::Swallow`, validate each, render,
//!   and write `Target` through `Codegen::Engine::Emit::Write` only when the
//!   text differs and `DryRun` is false.
//! - `MUST` validate every provider before writing (mechanism: loop over
//!   `Providers` with `?`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unreadable store, an invalid provider or a write failure as
//!   `Enum::Manifest` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Refuses an unreadable existing target through the write stage; a missing
//!   target compares as changed.
//! - Does not check the result of `create_dir_all` on the parent directory.
//! - Does not verify the generated TypeScript compiles.

/// Emit the Wind SwallowMap rule table from the store's provider rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the store cannot be read, a provider fails
/// validation, or the target cannot be written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let StorePath = LandRoot.join("Target").join("Knowledge.redb");

	// R17: the store is legacy-only; without it the provider rows are derived
	// from `Common::Workbench::IPC::Channel::Route::Swallow`, the single
	// declaration of the policy.
	let Providers = match crate::Build::Contract::Fact::Legacy::Fn()

		&& StorePath.is_file()

	{
		true => {
			Store::Inventory::Provider::Read(&StorePath).map_err(|Why| {
				Enum::Manifest(format!(
					"swallow rules: providers not read: {Why}"
				))
			})?
		},

		false => {
			crate::Derive::Provider::Fn::Fn(LandRoot).map_err(|Why| {
				Enum::Manifest(format!("swallow rules: {Why}"))
			})?
		},
	};

	for Each in &Providers {
		Store::Inventory::Provider::Validate(Path::new(""), Each)
			.map_err(|Why| Enum::Manifest(format!("swallow rules: {Why}")))?;
	}

	let Rendered = super::Render::Fn(&Providers).map_err(Enum::Manifest)?;

	let Text =
		crate::Codegen::Engine::Table::Validate::Fn("SwallowRules", &Rendered)?;

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let Emitted = crate::Codegen::Engine::Emit::Write::Fn(
		&TargetPath,

		&Text,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	Ok(Emitted.Changed)
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
