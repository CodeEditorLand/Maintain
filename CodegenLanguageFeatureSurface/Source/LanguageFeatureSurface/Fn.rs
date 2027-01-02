//! # CodegenLanguageFeatureSurface::LanguageFeatureSurface::Fn: emit Mountain's ILanguageFeaturesService map
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed
//!   `Store::Upstream::VSCodeSchema` and `Store::Upstream::VSCodeProtocol`
//!   facts and the Common `ProviderType` DTO source, hash them with the typed
//!   policy source into the derivation source digest, derive and gate the arm
//!   tables (`Derive::Fn`), render `ILanguageFeaturesService.rs`
//!   (`Render::Map`) and write it through
//!   `Generator::Codegen::Engine::Emit::Skip::Verbatim` only when bytes differ
//!   and `DryRun` is false. The renderer's plain `// #` module header carries
//!   the provenance banner because the artifact is an `include!` fragment.
//! - The map probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical facts/ProviderType/policy
//!   material (the serialized schema and protocol fact digests, the
//!   `ProviderType_Source` file digest and the `Policy::Path` source digest),
//!   its renderer identity/version and the generator producer before rendering;
//!   a hit whose existing output still has its recorded SHA-256 skips rendering
//!   and writing, and a miss renders, writes the verbatim artifact through the
//!   hosted changed-write path and records the pre-render marker on a real
//!   run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Skip::Verbatim` receives
//!   `DryRun` and compares without writing, and `Ticket::Record` is a no-op on a
//!   dry run).
//! - Refuses an unreadable fact or ProviderType source, an invalid policy row,
//!   a naming-gate violation and a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`;
//!   the Rust compile happens in Mountain.
//! - Does not touch the surface table, contract, module index or RPC outputs;
//!   `CodegenTransport::Output::Transport::SurfaceDescriptor` and
//!   `CodegenProtocol::Protocol` own those.
//! - Single output stays on shared `Emit::Skip::Verbatim`; the
//!   TokenStream renderer is intentionally serial because
//!   `proc_macro2::TokenStream` is `!Send`/`!Sync`.

/// Emit Mountain's `ProviderType` language-feature surface map.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts or the ProviderType source cannot be
/// read, the policy or facts are refused, or the write is refused.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Schema =
		Store::Upstream::VSCodeSchema::Read(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"language-feature surface: schema facts not read: {Why}"
			))
		})?;

	let Protocol =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"language-feature surface: protocol facts not read: {Why}"
			))
		})?;

	let Provider_Type_Text =
		Hosted::File::Reads::Read::Fn(&LandRoot.join(Constants::ProviderType_Source))
			.map_err(|Why| {
				RuntimeErrorEnum::Manifest(format!(
					"language-feature surface: ProviderType source not read: {Why}"
				))
			})?;

	let Schema_Text = serde_json::to_string(&Schema).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"language-feature surface: schema facts invalid: {Why}"
		))
	})?;

	let Protocol_Text = serde_json::to_string(&Protocol).map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"language-feature surface: protocol facts invalid: {Why}"
		))
	})?;

	let mut Digest_Input: Vec<u8> = Vec::new();

	Digest_Input.extend_from_slice(Schema_Text.as_bytes());

	Digest_Input.extend_from_slice(Protocol_Text.as_bytes());

	Digest_Input.extend_from_slice(Provider_Type_Text.as_bytes());

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let _Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Derived = super::Derive::Fn(
		&Provider_Type_Text,
		&Schema,
		&Protocol,
		&Policy::Authored,
	)
	.map_err(RuntimeErrorEnum::Manifest)?;

	let Schema_Digest = Hosted::Digest::Bytes::Fn(Schema_Text.as_bytes());

	let Protocol_Digest = Hosted::Digest::Bytes::Fn(Protocol_Text.as_bytes());

	let Provider_Digest =
		Hosted::Digest::Bytes::Fn(Provider_Type_Text.as_bytes());

	let Policy_Digest = Emit::Skip::Digest_File(&LandRoot.join(Policy::Path));

	let Material = Emit::Skip::Digest_Material(&[
		Schema_Digest.as_str(),
		Protocol_Digest.as_str(),
		Provider_Digest.as_str(),
		Policy_Digest.as_str(),
	]);

	let Changed = Emit::Skip::Verbatim(
		LandRoot,
		&LandRoot.join(Constants::Target),
		Constants::Producer,
		"Codegen::Generator::LanguageFeatureSurface::Render::Map/3",
		&Material,
		DryRun,
		"language-feature surface projection",
		|| super::Render::Map(&Derived),
	)?;

	Ok(Changed)
}

use std::path::Path;

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};

use super::{Constants, Policy};
