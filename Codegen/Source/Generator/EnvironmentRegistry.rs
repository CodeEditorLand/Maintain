//! # Codegen::Generator::EnvironmentRegistry: project the typed environment registry to Rust and TypeScript accessors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the generated Rust
//!   typed accessors from `Hosted::Environment::Render::Rust()` into
//!   `Substrate/Hosted/Source/Environment/Typed.rs`, the generated TypeScript
//!   compatibility barrel from `Hosted::Environment::Render::TypeScript()` into
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts`, the compact
//!   generic reader/writer module
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts` from
//!   `Hosted::Environment::Render::TypeScript_Reader()`, and one compact
//!   per-owner accessor module
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry/<Owner>.ts` for
//!   every `Hosted::Environment::Render::Owners()` entry from
//!   `Hosted::Environment::Render::TypeScript_Owner(Owner)`, writing only when
//!   the bytes differ and `DryRun` is false, and return whether any file
//!   changed.
//! - `MUST` derive every byte from the one authored row table in
//!   `Substrate/Hosted/Source/Environment/Registry.rs` (mechanism: the Hosted
//!   renderers are the only source of text; no variable name, default or
//!   allowed value is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projections
//!   stay byte-identical to the `environment-registry` validator (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance line).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Verbatim` with the canonical registry material, renderer
//!   identity and producer before rendering; a hit whose existing output still
//!   has its recorded SHA-256 skips rendering and writing, and a miss renders,
//!   writes verbatim through `Hosted::File::WriteChanged` (or compares on a dry
//!   run) and records the pre-render marker on a real run.
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate rows; the registry owns the rows, and the
//!   `environment-registry` validator checks freshness and the raw-read
//!   ratchet.
//! - No post-formatting step: the renderers emit tab-indented, LF-terminated
//!   output.
//!
//! Schema index: `EnvironmentRegistry` declares the generated environment
//! accessor projections.

/// Emit the generated Rust and TypeScript environment accessors.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Rust_At = LandRoot.join("Substrate/Hosted/Source/Environment/Typed.rs");

	let TypeScript_At = LandRoot
		.join("Element/Common/TypeScript/Generated/EnvironmentRegistry.ts");

	let TypeScript_Reader_At = LandRoot.join(
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
	);

	let Producer = "Maintain Codegen EnvironmentRegistry";

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			"environment-registry",
		]);

	let mut Changed = ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&Rust_At,
		Producer,
		"Codegen::Generator::EnvironmentRegistry::RenderRust/1",
		&Material,
		DryRun,
		"environment registry rust projection",
		Hosted::Environment::Render::Rust,
	)?;

	Changed |= ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&TypeScript_At,
		Producer,
		"Codegen::Generator::EnvironmentRegistry::RenderTypeScript/1",
		&Material,
		DryRun,
		"environment registry typescript projection",
		Hosted::Environment::Render::TypeScript,
	)?;

	Changed |= ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
		LandRoot,
		&TypeScript_Reader_At,
		Producer,
		"Codegen::Generator::EnvironmentRegistry::RenderTypeScriptReader/1",
		&Material,
		DryRun,
		"environment registry typescript reader projection",
		Hosted::Environment::Render::TypeScript_Reader,
	)?;

	for Owner in Hosted::Environment::Render::Owners() {
		let Relative = format!(
			"Element/Common/TypeScript/Generated/EnvironmentRegistry/{Owner}.ts"
		);

		let Owner_Material =
			::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
				Material.as_str(),
				Owner,
			]);

		Changed |= ::Generator::Codegen::Engine::Emit::Skip::Verbatim(
			LandRoot,
			&LandRoot.join(&Relative),
			Producer,
			"Codegen::Generator::EnvironmentRegistry::RenderTypeScriptOwner/1",
			&Owner_Material,
			DryRun,
			"environment registry typescript owner projection",
			|| Hosted::Environment::Render::TypeScript_Owner(Owner),
		)?;
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
