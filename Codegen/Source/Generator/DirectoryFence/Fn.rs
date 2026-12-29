//! # Codegen::Generator::DirectoryFence::Fn: emit the four directory fence projections
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render and write each
//!   target in `Constants::Targets::Const` through
//!   `Codegen::Engine::Emit::Write`, honoring `DryRun`, and return whether any
//!   file changed.
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a render or write failure as `Enum::Manifest` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify the generated Rust compiles beyond `Emit::Write`'s Rust
//!   parse; the fences are plain constant tables.

/// Emit the four directory fence projections from the shared fence owner.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<::Generator::Codegen::Engine::Emit::Struct::Struct> =
		Vec::new();

	for Target in super::Constants::Targets::Const {
		Emits.push(::Generator::Codegen::Engine::Emit::Write::Bytes::Fn(
			&LandRoot.join(Target.Path),
			super::Render::Fn(Target).into_bytes(),
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?);
	}

	Ok(::Generator::Codegen::Engine::Show::Fn("directory-fence", &Emits))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
