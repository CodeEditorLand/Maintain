//! # Codegen::Output::Transport::Fn: emit the generated Rust and TypeScript transport manifests
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the model through
//!   `Derive::Transport::Fn`, validate it with
//!   `Common::Transport::Manifest::Validate::Manifest`, render and validate
//!   both files, and write each through `Codegen::Engine::Emit::Write` only
//!   when its bytes differ and `DryRun` is false; return whether either file
//!   changed.
//! - `MUST` derive the rows, never read the committed manifest as input
//!   (mechanism: `Derive::Transport::Fn` reads only the source tables).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, validation, rendering or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not switch a runtime dispatcher to the generated rows; the manifest
//!   is a declaration table and the adapters consume it later.
//! - Does not verify that a row's handler executes or that a wire is mounted;
//!   the coverage tests check the source-to-manifest relation.

/// Emit the generated Rust and TypeScript transport manifests.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the rows cannot be derived, validated or
/// rendered, or when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let Model = crate::Derive::Transport::Fn::Fn(LandRoot)?;

	Common::Transport::Manifest::Validate::Manifest(
		&Model.Entries,

		&Model.Channels,
	)
	.map_err(|Why| Enum::Manifest(format!("transport: {Why}")))?;

	let Rust = super::Rust::RenderRust::Fn(&Model);

	syn::parse_file(&Rust).map_err(|Why| {
		Enum::Manifest(format!(
			"transport: generated Rust does not parse: {Why}"
		))
	})?;

	let Ts = super::TypeScript::RenderTs::Fn(&Model)?;

	let RustPath = LandRoot.join(super::Constants::RustTarget::Const);

	let TsPath = LandRoot.join(super::Constants::TsTarget::Const);

	let RustEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&RustPath,

		&Rust,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	let TsEmit = crate::Codegen::Engine::Emit::Write::Fn(
		&TsPath,

		&Ts,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	Ok(RustEmit.Changed || TsEmit.Changed)
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
