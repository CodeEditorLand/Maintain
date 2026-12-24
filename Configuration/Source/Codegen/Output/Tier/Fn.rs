//! # Codegen::Output::Tier::Fn: emit the tier mirror from the one capability table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table through the TypeScript machine over the
//!   authored `Tier.ts` skeleton, write it through
//!   `Codegen::Engine::Emit::Write` when its bytes differ and `DryRun` is
//!   false, and return whether it changed.
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a write or comparison failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not generate a Cocoon mirror; `Mirrors` lists only Wind.
//! - Does not verify the generated TypeScript compiles.

/// Emit the tier mirror from the one capability table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a capability default is not one of its
/// values, the mirror cannot be rendered, or the mirror cannot be compared or
/// written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<crate::Codegen::Engine::Emit::Struct::Struct> =
		Vec::new();

	for (Element, Relative) in super::Table::Mirrors::Const {
		let Text = super::Render::Fn(Element)?;

		let At = LandRoot.join(Relative);

		Emits.push(crate::Codegen::Engine::Emit::Write::Fn(
			&At,
			&Text,
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?);
	}

	Ok(crate::Codegen::Engine::Show::Fn("tier", &Emits))
}

use std::path::Path;

use crate::Runtime::Error::Result::Type;
