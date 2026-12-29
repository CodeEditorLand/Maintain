//! # Codegen::Generator::EnvironmentRegistry: project the typed environment registry to Rust and TypeScript accessors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the generated Rust
//!   typed accessors from `Hosted::Environment::Render::Rust()` into
//!   `Substrate/Hosted/Source/Environment/Typed.rs` and the generated
//!   TypeScript accessors from `Hosted::Environment::Render::TypeScript()` into
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts` plus the
//!   compact generic reader module
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts` from
//!   `Hosted::Environment::Render::TypeScript_Reader()`, writing only when the
//!   bytes differ and `DryRun` is false, and return whether any file changed.
//! - `MUST` derive every byte from the one authored row table in
//!   `Substrate/Hosted/Source/Environment/Registry.rs` (mechanism: the Hosted
//!   renderers are the only source of text; no variable name, default or
//!   allowed value is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projections
//!   stay byte-identical to the `environment-registry` validator (mechanism:
//!   `Hosted::File::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance line).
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
	let Rust_Text = Hosted::Environment::Render::Rust();

	let TypeScript_Text = Hosted::Environment::Render::TypeScript();

	let TypeScript_Reader_Text = Hosted::Environment::Render::TypeScript_Reader();

	let Rust_At = LandRoot.join("Substrate/Hosted/Source/Environment/Typed.rs");

	let TypeScript_At = LandRoot
		.join("Element/Common/TypeScript/Generated/EnvironmentRegistry.ts");

	let TypeScript_Reader_At = LandRoot.join(
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
	);

	if DryRun {
		let Rust_Changed = std::fs::read_to_string(&Rust_At).ok().as_deref()
			!= Some(Rust_Text.as_str());

		let TypeScript_Changed =
			std::fs::read_to_string(&TypeScript_At).ok().as_deref()
				!= Some(TypeScript_Text.as_str());

		let TypeScript_Reader_Changed =
			std::fs::read_to_string(&TypeScript_Reader_At)
				.ok()
				.as_deref()
				!= Some(TypeScript_Reader_Text.as_str());

		return Ok(
			Rust_Changed || TypeScript_Changed || TypeScript_Reader_Changed,
		);
	}

	let mut Changed = Hosted::File::WriteChanged::Fn(&Rust_At, &Rust_Text)
		.map_err(|Why| {
			Enum::Manifest(format!(
				"environment registry rust projection: {Why}"
			))
		})?;

	Changed |= Hosted::File::WriteChanged::Fn(&TypeScript_At, &TypeScript_Text)
		.map_err(|Why| {
			Enum::Manifest(format!(
				"environment registry typescript projection: {Why}"
			))
		})?;

	Changed |= Hosted::File::WriteChanged::Fn(
		&TypeScript_Reader_At,
		&TypeScript_Reader_Text,
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"environment registry typescript reader projection: {Why}"
		))
	})?;

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
