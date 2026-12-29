//! # Codegen::Generator::DirectoryFence::Fn: emit the three directory fence projections
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render and write each
//!   target in `Constants::Targets::Const` through
//!   `Codegen::Engine::Emit::Write`, honoring `DryRun`, and return whether any
//!   file changed.
//! - Each target probes the shared `Hosted::Stage::Cache` through
//!   `Emit::Skip::Fn` with its fence material, renderer identity and producer
//!   before rendering; a hit whose existing output still has its recorded
//!   SHA-256 skips rendering and writing, and a miss renders, writes through the
//!   one write stage and records the pre-render marker on a real run.
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a render or write failure as `Enum::Manifest` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify the generated Rust compiles beyond `Emit::Write`'s Rust
//!   parse; the fences are plain constant tables.

/// Emit the three directory fence projections from the shared fence owner.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<::Generator::Codegen::Engine::Emit::Struct::Struct> =
		Vec::new();

	for Target in super::Constants::Targets::Const {
		Emits.push(::Generator::Codegen::Engine::Emit::Skip::Fn(
			LandRoot,
			&LandRoot.join(Target.Path),
			super::Constants::Producer::Const,
			"Codegen::Generator::DirectoryFence::Render/1",
			&super::Render::Material(Target),
			DryRun,
			|| Ok(super::Render::Fn(Target).into_bytes()),
		)?);
	}

	Ok(::Generator::Codegen::Engine::Show::Fn("directory-fence", &Emits))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
