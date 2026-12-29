//! # Codegen::Generator::Surface::Fn: emit Mountain's surface tables and Derived::Surface rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest facts
//!   (`Store::Upstream::VSCodeProtocol`, `Store::Upstream::VSCodeDTSSurface` and
//!   `Store::Upstream::VSCodeSchema`), hash their serializations and the typed
//!   policy source into the derivation source digest, derive the surface row set
//!   (`Rows::Derive`), render Mountain's `Configuration/Generated/Surface/
//!   Surfaces.rs`, `Contract.rs`, slim `Module.rs` and `Configuration/Override/
//!   Surface/Surfaces.rs` (`Render`), write each file through
//!   `Codegen::Engine::Emit::Write` only when bytes differ and `DryRun` is
//!   false, and publish the same rows as typed `Store::Derived::Kind::Surface`
//!   rows through `Store::Derived::Publish::Fn` after a real emit.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the derived store is published only when `DryRun` is false).
//! - `MUST NOT` emit a JSON artifact: the Rest facts and the typed policy owner
//!   are inputs only, and the generated Rust files plus the typed redb rows are
//!   the consumer surfaces.
//! - Refuses a missing or malformed fact, an invalid policy row, an undeclared
//!   override or shortcut surface, a duplicate row and a write or publish failure
//!   as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`;
//!   the Rust compile happens in the owning Element.
//! - Does not touch `RPC.rs`, the Vine outputs or the `ILanguageFeaturesService`
//!   map; `Codegen::Generator::Protocol` and
//!   `Codegen::Generator::LanguageFeatureSurface` own those.

/// Emit Mountain's surface tables, override mirror and Derived::Surface rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts cannot be read, the policy or facts are
/// refused, or a write or publish is refused.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Protocol =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!("surface: protocol facts not read: {Why}"))
		})?;

	let Dts =
		Store::Upstream::VSCodeDTSSurface::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!("surface: d.ts surface facts not read: {Why}"))
		})?;

	let Schema =
		Store::Upstream::VSCodeSchema::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!("surface: schema facts not read: {Why}"))
		})?;

	let mut Digest_Input:Vec<u8> = Vec::new();

	for Text in [
		serde_json::to_string(&Protocol).map_err(|Why| {
			Enum::Manifest(format!("surface: protocol facts invalid: {Why}"))
		})?,
		serde_json::to_string(&Dts).map_err(|Why| {
			Enum::Manifest(format!("surface: d.ts surface facts invalid: {Why}"))
		})?,
		serde_json::to_string(&Schema).map_err(|Why| {
			Enum::Manifest(format!("surface: schema facts invalid: {Why}"))
		})?,
	] {
		Digest_Input.extend_from_slice(Text.as_bytes());
	}

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Rows = super::Rows::Derive(&Protocol, &Dts, &Schema, &Policy::Authored)
		.map_err(Enum::Manifest)?;

	let Surfaces_Text = super::Render::Surfaces(&Rows);

	let Contract_Text = super::Render::Contract();

	let Module_Text = super::Render::Module();

	let Override_Text = super::Render::Override_Surfaces(&Rows);

	let mut Changed = false;

	for (Target, Text) in [
		(Constants::Surfaces_Target, Surfaces_Text.as_str()),
		(Constants::Contract_Target, Contract_Text.as_str()),
		(Constants::Module_Target, Module_Text.as_str()),
		(Constants::Override_Target, Override_Text.as_str()),
	] {
		let Emitted = ::Generator::Codegen::Engine::Emit::Write::Fn(
			&LandRoot.join(Target),
			Text,
			Constants::Producer,
			DryRun,
			None,
		)?;

		Changed |= Emitted.Changed;
	}

	if !DryRun {
		let Derived = super::Derived::Rows(&Rows, &Source_Digest);

		Store::Derived::Publish::Fn(&Store_Path, &Derived).map_err(|Why| {
			Enum::Manifest(format!("surface derived store: {Why}"))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};

use super::{Constants, Policy};