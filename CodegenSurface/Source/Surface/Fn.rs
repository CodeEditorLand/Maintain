//! # CodegenSurface::Surface::Fn: emit Mountain's surface tables and Derived::Surface rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest facts
//!   (`Store::Upstream::VSCodeProtocol`, `Store::Upstream::VSCodeDTSSurface`
//!   and `Store::Upstream::VSCodeSchema`), hash their serializations and the
//!   typed policy source into the derivation source digest, derive the surface
//!   row set (`Rows::Derive`), render Mountain's
//!   `Configuration/Generated/Surface/ Surfaces.rs`, `Contract.rs`, slim
//!   `Module.rs` and `Configuration/Override/ Surface/Surfaces.rs` (`Render`),
//!   write each missed file through `Output::Batch::Bytes` (shared
//!   `Emit::Skip::Begin`/`Emit::Write`, ordered writes) only when bytes differ
//!   and `DryRun` is false, and publish the same rows as typed
//!   `Store::Derived::Kind::Surface` rows through `Store::Derived::Publish::Fn`
//!   after a real emit.
//! - Each artifact probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes`/`Emit::Skip::Begin` with the canonical facts/policy
//!   material (the serialized protocol, d.ts surface and schema fact digests and
//!   the `Policy::Path` source digest), its renderer identity/version and the
//!   generator producer before rendering; a hit whose existing output still has
//!   its recorded SHA-256 skips rendering and writing, missed artifacts render
//!   concurrently on the bounded ordered pool, then write through the one write
//!   stage in declaration order and record their pre-render markers on a real
//!   run.
//! - `MUST NOT` write in a dry run (mechanism: `Output::Batch::Bytes`/
//!   `Emit::Write` receives `DryRun`, `Ticket::Record` is a no-op on a dry run,
//!   and the derived store is published only when `DryRun` is false).
//! - `MUST NOT` emit a JSON artifact: the Rest facts and the typed policy owner
//!   are inputs only, and the generated Rust files plus the typed redb rows are
//!   the consumer surfaces.
//! - Refuses a missing or malformed fact, an invalid policy row, an undeclared
//!   override or shortcut surface, a duplicate row and a write or publish
//!   failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered Rust beyond `Hosted::Code::Pretty`;
//!   the Rust compile happens in the owning Element.
//! - Does not touch `RPC.rs`, the Vine outputs or the
//!   `ILanguageFeaturesService` map; `CodegenProtocol::Protocol` and
//!   `CodegenLanguageFeatureSurface::LanguageFeatureSurface` own those.
//! - The four independent files render misses concurrently through
//!   `Output::Batch::Bytes`; each file's TokenStream/prettyplease body stays
//!   serial inside its worker because `proc_macro2::TokenStream` is
//!   `!Send`/`!Sync`.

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

	let Dts = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path).map_err(
		|Why| {
			Enum::Manifest(format!(
				"surface: d.ts surface facts not read: {Why}"
			))
		},
	)?;

	let Schema =
		Store::Upstream::VSCodeSchema::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!("surface: schema facts not read: {Why}"))
		})?;

	let Protocol_Text = serde_json::to_string(&Protocol).map_err(|Why| {
		Enum::Manifest(format!("surface: protocol facts invalid: {Why}"))
	})?;

	let Dts_Text = serde_json::to_string(&Dts).map_err(|Why| {
		Enum::Manifest(format!("surface: d.ts surface facts invalid: {Why}"))
	})?;

	let Schema_Text = serde_json::to_string(&Schema).map_err(|Why| {
		Enum::Manifest(format!("surface: schema facts invalid: {Why}"))
	})?;

	let mut Digest_Input:Vec<u8> = Vec::new();

	for Text in [&Protocol_Text, &Dts_Text, &Schema_Text] {
		Digest_Input.extend_from_slice(Text.as_bytes());
	}

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Rows = super::Rows::Derive(&Protocol, &Dts, &Schema, &Policy::Authored)
		.map_err(Enum::Manifest)?;

	let Protocol_Digest = Hosted::Digest::Bytes::Fn(Protocol_Text.as_bytes());

	let Dts_Digest = Hosted::Digest::Bytes::Fn(Dts_Text.as_bytes());

	let Schema_Digest = Hosted::Digest::Bytes::Fn(Schema_Text.as_bytes());

	let Policy_Digest = Emit::Skip::Digest_File(&LandRoot.join(Policy::Path));

	let Material = Emit::Skip::Digest_Material(&[
		Protocol_Digest.as_str(),
		Dts_Digest.as_str(),
		Schema_Digest.as_str(),
		Policy_Digest.as_str(),
	]);

	let Changed = ::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::Surfaces_Target),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Surface::Render::Surfaces/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Render::Surfaces(&Rows).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::Contract_Target),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Surface::Render::Contract/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Render::Contract().into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::Module_Target),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Surface::Render::Module/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(super::Render::Module().into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::Override_Target),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Surface::Render::OverrideSurfaces/1",
				Material,
				Render: Box::new(|| {
					Ok(super::Render::Override_Surfaces(&Rows).into_bytes())
				}),
			},
		],
	)?;

	if !DryRun {
		let Derived = super::Derived::Rows(&Rows, &Source_Digest);

		Store::Derived::Publish::Fn(&Store_Path, &Derived).map_err(|Why| {
			Enum::Manifest(format!("surface derived store: {Why}"))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Enum, Result::Type},
};

use super::{Constants, Policy};
