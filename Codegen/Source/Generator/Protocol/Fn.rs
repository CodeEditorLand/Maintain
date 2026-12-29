//! # Codegen::Generator::Protocol::Fn: emit Mountain/Vine RPC tables, Vine proto and Derived::Protocol rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   protocol fact (`Store::Upstream::VSCodeProtocol`), hash the fact
//!   serialization and the typed policy source into the derivation source
//!   digest, derive the ExtHostRPC row set and digests (`Rows::Derive`), render
//!   Mountain's `Configuration/Generated/Surface/RPC.rs`, Vine's
//!   `Configuration/Generated/RPC.rs`, `Module.rs` and `Protocol.proto`
//!   (`Render`), write each file through `Codegen::Engine::Emit::Skip::Fn`
//!   only when bytes differ and `DryRun` is false, and publish the same rows as
//!   typed `Store::Derived::Kind::Protocol` rows through
//!   `Store::Derived::Publish::Fn` after a real emit.
//! - Each artifact probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Fn` with the canonical protocol-fact/policy material (the
//!   serialized upstream protocol fact digest and the `Policy::Path` source
//!   digest), its renderer identity/version and the generator producer before
//!   rendering; a hit whose existing output still has its recorded SHA-256
//!   skips rendering and writing, and a miss renders, writes through the one
//!   write stage and records the pre-render marker on a real run.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Skip::Fn` receives
//!   `DryRun`, `Ticket::Record` is a no-op on a dry run, and the derived store
//!   is published only when `DryRun` is false).
//! - `MUST NOT` emit a JSON artifact: the Rest protocol fact and the typed
//!   policy owner are inputs only, and the generated Rust/proto files plus the
//!   typed redb rows are the consumer surfaces.
//! - Refuses a missing or malformed protocol fact, an invalid policy row, a
//!   malformed surface and a write or publish failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not compile-check the rendered Rust or proto beyond `Hosted::Code::
//!   Pretty`; the Rust compile happens in the owning Elements.
//! - Does not touch Mountain's surface/contract/route outputs or the Cocoon
//!   MainThread protocol outputs.

/// Emit the Mountain/Vine RPC tables, Vine proto and Derived::Protocol rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when facts cannot be read, the policy or facts are
/// refused, or a write or publish is refused.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts =
		Store::Upstream::VSCodeProtocol::Read(&Store_Path).map_err(|Why| {
			Enum::Manifest(format!("protocol: facts not read: {Why}"))
		})?;

	let Facts_Text = serde_json::to_string(&Facts).map_err(|Why| {
		Enum::Manifest(format!("protocol: facts invalid: {Why}"))
	})?;

	let mut Digest_Input = Facts_Text.as_bytes().to_vec();

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Rows =
		super::Rows::Derive(&Facts, &Policy::Authored).map_err(Enum::Manifest)?;

	let Facts_Digest = Hosted::Digest::Bytes::Fn(Facts_Text.as_bytes());

	let Policy_Digest = Emit::Skip::Digest_File(&LandRoot.join(Policy::Path));

	let Material = Emit::Skip::Digest_Material(&[
		Facts_Digest.as_str(),
		Policy_Digest.as_str(),
	]);

	let mut Changed = false;

	Changed |= Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Constants::Mountain_Target),
		Constants::Producer,
		"Codegen::Generator::Protocol::Render::MountainRPC/1",
		&Material,
		DryRun,
		|| Ok(super::Render::Mountain_RPC(&Rows).into_bytes()),
	)?
	.Changed;

	Changed |= Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Constants::Vine_RPC_Target),
		Constants::Producer,
		"Codegen::Generator::Protocol::Render::VineRPC/1",
		&Material,
		DryRun,
		|| Ok(super::Render::Vine_RPC(&Rows).into_bytes()),
	)?
	.Changed;

	Changed |= Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Constants::Vine_Module_Target),
		Constants::Producer,
		"Codegen::Generator::Protocol::Render::VineModule/1",
		&Material,
		DryRun,
		|| Ok(super::Render::Vine_Module().into_bytes()),
	)?
	.Changed;

	Changed |= Emit::Skip::Fn(
		LandRoot,
		&LandRoot.join(Constants::Vine_Proto_Target),
		Constants::Producer,
		"Codegen::Generator::Protocol::Render::VineProto/1",
		&Material,
		DryRun,
		|| Ok(super::Render::Vine_Proto(&Rows).into_bytes()),
	)?
	.Changed;

	if !DryRun {
		let Derived = super::Derived::Rows(&Rows, &Source_Digest);

		Store::Derived::Publish::Fn(&Store_Path, &Derived).map_err(|Why| {
			Enum::Manifest(format!("protocol derived store: {Why}"))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Codegen::Engine::Emit;
use ::Generator::Runtime::Error::{Enum, Result::Type};

use super::{Constants, Policy};
