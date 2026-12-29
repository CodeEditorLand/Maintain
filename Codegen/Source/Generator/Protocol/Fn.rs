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
//!   (`Render`), write each file through `Codegen::Engine::Emit::Write` only
//!   when bytes differ and `DryRun` is false, and publish the same rows as
//!   typed `Store::Derived::Kind::Protocol` rows through
//!   `Store::Derived::Publish::Fn` after a real emit.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and the derived store is published only when `DryRun` is false).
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

	let mut Digest_Input = Facts_Text.into_bytes();

	Digest_Input.extend_from_slice(include_str!("Policy.rs").as_bytes());

	let Source_Digest = Hosted::Digest::Bytes::Fn(&Digest_Input);

	let Rows =
		super::Rows::Derive(&Facts, &Policy::Authored).map_err(Enum::Manifest)?;

	let Mountain_Text = super::Render::Mountain_RPC(&Rows);

	let Vine_Text = super::Render::Vine_RPC(&Rows);

	let Vine_Module_Text = super::Render::Vine_Module();

	let Vine_Proto_Text = super::Render::Vine_Proto(&Rows);

	let mut Changed = false;

	for (Target, Text) in [
		(Constants::Mountain_Target, Mountain_Text.as_str()),
		(Constants::Vine_RPC_Target, Vine_Text.as_str()),
		(Constants::Vine_Module_Target, Vine_Module_Text.as_str()),
		(Constants::Vine_Proto_Target, Vine_Proto_Text.as_str()),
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
			Enum::Manifest(format!("protocol derived store: {Why}"))
		})?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};

use super::{Constants, Policy};

