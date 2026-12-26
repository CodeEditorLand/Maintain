//! # Codegen::Output::Eliminated::Stage::ImplApplyStage: the `Apply::Stage` trait impl
//!
//! ## Contract
//!
//! - `impl Store::Build::Generation::Effect::Apply::Stage for Struct`: forms
//!   and stamps one generated text through `Eliminated::Fn` and the shared
//!   validation gate, then writes, compares or deletes one file.
//!
//! ## Limits
//!
//! - Does not type-check Rust, JSON, Markdown, JavaScript or JSX; the
//!   TypeScript extensions pass through the tsrs gate and JavaScript keeps the
//!   `Eliminate` error-count guard.

impl Store::Build::Generation::Effect::Apply::Stage::Trait
	for super::Contract::Struct
{

	fn Write(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String> {
		let Final = super::super::Prepare::Fn(At, Bytes, Producer)?;

		Hosted::File::WriteChanged::Fn(At, &Final)
			.map_err(|Why| format!("{}: {Why}", At.display()))
	}

	fn Changed(
		&self,

		At:&Path,

		Bytes:&[u8],

		Producer:&str,
	) -> Result<bool, String> {
		let Final = super::super::Prepare::Fn(At, Bytes, Producer)?;

		let Existing = match std::fs::read(At) {
			Ok(Existing) => Some(Existing),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

			Err(Cause) => {
				return Err(format!("{}: {Cause}", At.display()));
			},
		};

		Ok(match Existing {
			Some(Existing) => Existing != Final.as_bytes(),

			None => true,
		})
	}

	fn Delete(&self, At:&Path) -> Result<bool, String> {
		match std::fs::remove_file(At) {
			Ok(()) => Ok(true),

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				Ok(false)
			},

			Err(Cause) => Err(format!("{}: {Cause}", At.display())),
		}
	}
}

use std::path::Path;
