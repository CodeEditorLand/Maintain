//! # Codegen::Generator::LanguageFeatureSurface::Fn: emit Mountain's ILanguageFeaturesService map
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed
//!   `Store::Upstream::VSCodeSchema` and `Store::Upstream::VSCodeProtocol` facts
//!   and the Common `ProviderType` DTO source, hash them with the typed policy
//!   source into the derivation source digest, derive and gate the arm tables
//!   (`Derive::Fn`), render `ILanguageFeaturesService.rs` (`Render::Map`) and
//!   write it through `Codegen::Engine::Emit::Write` only when bytes differ and
//!   `DryRun` is false.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`).
//! - Refuses an unreadable fact or ProviderType source, an invalid policy row, a
//!   naming-gate violation and a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`; the
//!   Rust compile happens in Mountain.
//! - Does not touch the surface table, contract, module index or RPC outputs;
//!   `Codegen::Generator::Surface` and `Codegen::Generator::Protocol` own those.

/// Emit Mountain's `ProviderType` language-feature surface map.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts or the ProviderType source cannot be read,
/// the policy or facts are refused, or the write is refused.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Schema =
		Store::Upstream::VSCodeSchema::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!(
				"language-feature surface: schema facts not read: {Why}"
			))
		})?;

	let Protocol =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!(
				"language-feature surface: protocol facts not read: {Why}"
			))
		})?;

	let Provider_Type_Text = Hosted::File::Read::Fn(
		&LandRoot.join(Constants::ProviderType_Source),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"language-feature surface: ProviderType source not read: {Why}"
		))
	})?;

	let mut Digest_Input:Vec<u8> = Vec::new();

	Digest_Input.extend_from_slice(
		serde_json::to_string(&Schema)
			.map_err(|Why| {
				Enum::Manifest(format!(
					"language-feature surface: schema facts invalid: {Why}"
				))
			})?
			.as_bytes(),
	);

	Digest_Input.extend_from_slice(
		serde_json::to_string(&Protocol)
			.map_err(|Why| {
				Enum::Manifest(format!(
					"language-feature surface: protocol facts invalid: {Why}"
				))
			})?
			.as_bytes(),
	);

	Digest_Input.extend_from_slice(Provider_Type_Text.as_bytes());

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let _Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Derived =
		super::Derive::Fn(&Provider_Type_Text, &Schema, &Protocol, &Policy::Authored)
			.map_err(Enum::Manifest)?;

	let Text = super::Render::Map(&Derived);

	let Emitted = ::Generator::Codegen::Engine::Emit::Write::Fn(
		&LandRoot.join(Constants::Target),
		&Text,
		Constants::Producer,
		DryRun,
		None,
	)?;

	Ok(Emitted.Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};

use super::{Constants, Policy};