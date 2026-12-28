//! # Codegen::Generator::EnvironmentRegistry: project the typed environment registry to Rust and TypeScript accessors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the generated Rust
//!   typed accessors from `Hosted::Environment::Render::Rust()` into
//!   `Substrate/Hosted/Source/Environment/Typed.rs` and the generated
//!   TypeScript accessors from `Hosted::Environment::Render::TypeScript()` into
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts`, writing only
//!   when the bytes differ and `DryRun` is false, and return whether either
//!   file changed.
//! - `MUST` derive every byte from the one authored row table in
//!   `Substrate/Hosted/Source/Environment/Registry.rs` (mechanism: the Hosted
//!   renderers are the only source of text; no variable name, default or
//!   allowed value is repeated here).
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

	let Producer = "Maintain Codegen EnvironmentRegistry";

	let Rust_Text = Hosted::Environment::Render::Rust();

	let Rust_Path = "Substrate/Hosted/Source/Environment/Typed.rs";

	let TypeScript_Text = Hosted::Environment::Render::TypeScript();

	let TypeScript_Path =
		"Element/Common/TypeScript/Generated/EnvironmentRegistry.ts";

	let Rust_Changed = Emit::Write::Fn(
		&LandRoot.join(Rust_Path),

		&Rust_Text,

		Producer,

		DryRun,

		None,
	)?
	.Changed;

	let TypeScript_Changed = Emit::Write::Fn(
		&LandRoot.join(TypeScript_Path),

		&TypeScript_Text,

		Producer,

		DryRun,

		None,
	)?
	.Changed;

	Ok(Rust_Changed || TypeScript_Changed)
}

use std::path::Path;

use crate::{Codegen::Engine::Emit, Runtime::Error::Result::Type};
