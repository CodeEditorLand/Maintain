//! # CodegenMainThreadProtocol::MainThreadProtocol::Fn: emit the generated MainThread protocol table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> ErrorResultType<bool>`: read the Rest
//!   protocol facts (`Store::Upstream::VSCodeProtocol`), hash the facts plus
//!   the typed `Policy::Authored` source into `Source_Digest`, derive the rows
//!   through `Derive::Rows::Fn` on every run, probe
//!   `Generator::Codegen::Engine::Emit::Skip::Fn` keyed on the digest, producer
//!   and renderer identity, render only on a miss through
//!   `Render::TypeScript::Fn`, publish the typed rows through
//!   `Publish::Shared::Fn` on a real run, and return whether the generated
//!   module changed.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol`; the parent
//!   module owns the shared contract.

/// Emit the generated MainThread protocol table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts cannot be read, the typed policy cannot
/// be derived, or the rendered table or write is refused.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"main-thread protocol: facts not read: {Why}"
			))
		})?;

	let FactsText = serde_json::to_string(&Facts).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"main-thread protocol: facts invalid: {Why}"
		))
	})?;

	let mut Digest_Input = FactsText.into_bytes();

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	// Derive rows on every run: real runs publish them even on a pre-render
	// hit, and dry runs keep the contract validation; the pre-render skip wraps
	// only the TypeScript text render.
	let Derived =
		Derived_Rows(LandRoot, &Facts, &Policy::Authored, &Source_Digest)
			.map_err(RuntimeErrorEnum::Manifest)?;

	let Emitted = ::Generator::Codegen::Engine::Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Target),
		Producer,
		Renderer,
		&Source_Digest,
		DryRun,
		|| Ok(Render(&Derived).into_bytes()),
	)?;

	if !DryRun {
		Publish(&Store_Path, &Derived.Store_Rows).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"main-thread protocol derived store: {Why}"
			))
		})?;
	}

	Ok(Emitted.Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::MainThreadProtocol::{
	Constants::{
		Producer::Const as Producer,
		Renderer::Const as Renderer,
		Target::Const as Target,
	},
	Derive::Rows::Fn as Derived_Rows,
	Policy,
	Publish::Shared::Fn as Publish,
	Render::TypeScript::Fn as Render,
};
