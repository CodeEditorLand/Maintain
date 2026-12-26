//! # Codegen::Generator::Services::Run: emit the Sky bridge Services declarations
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the manifest and
//!   facts, validate, render, validate the TypeScript, write
//!   `Element/Sky/Source/Function/Sky/Bridge/Services.d.ts` through
//!   `Codegen::Engine::Emit::Write` only when its bytes differ and `DryRun` is
//!   false, and return whether it changed.
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses an unreadable manifest, an unresolved fact, an absent fact member
//!   or a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not extract new fact rows from upstream; the authored manifest names
//!   the rows Rest already generated.
//! - Does not check the result of `create_dir_all`; the generated directory
//!   already exists in the tree.
//! - The committed `Services.d.ts` predates the OXC `Module` codegen format:
//!   `Codegen_DryRun_Unchanged` compares it with the renderer at check time,
//!   and a `Maintain Codegen Services` run is the regeneration follow-up
//!   (interface members collapse to one line, object type literals expand to
//!   one member per line, blank lines and trailing commas drop).

/// Emit the Sky bridge Services declarations from the authored manifest and
/// the Rest fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the manifest or facts cannot be read, the
/// manifest does not validate, the generated TypeScript does not parse, or the
/// target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {

	let Manifest = super::Read::Fn(LandRoot)?;

	let (Services, Schemas) = super::Facts::Fn(LandRoot)?;

	super::Check::Validate::Fn(&Manifest, &Services, &Schemas)
		.map_err(Enum::Manifest)?;

	let Rendered = super::Render::Fn(&Manifest)?;

	let Text =
		crate::Codegen::Engine::Table::Validate::Fn("Services", &Rendered)?;

	let TargetPath = LandRoot.join(super::Constants::Target::Const);

	let Emitted = crate::Codegen::Engine::Emit::Write::Fn(
		&TargetPath,

		&Text,

		super::Constants::Producer::Const,

		DryRun,

		None,
	)?;

	Ok(Emitted.Changed)
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
