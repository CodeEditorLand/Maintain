//! # Codegen::Generator::DTO::Fn: emit the generated Sky DTO declarations and Mountain aliases
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: derive the Common DTO
//!   project through `Derive::DTO::Derive::Surface::Fn::Fn`, render every family's Sky and Mountain
//!   output, and write each through `Codegen::Engine::Emit::Write` only when
//!   its bytes differ and `DryRun` is false; return whether any output
//!   changed.
//! - `MUST` read the DTO facts from `Derive::DTO`, never from a second DTO
//!   list (mechanism: one `Project`).
//! - `MUST NOT` write in a dry run (mechanism: `Emit::Write` receives `DryRun`
//!   and compares without writing).
//! - Refuses a derivation, render, parse or write failure as
//!   `Enum::Manifest`.
//!
//! ## Limits
//!
//! - A serde-tagged data enum is declared as the union of its payload types;
//!   the discriminant key stays with the Rust serde attribute.

/// Emit the generated Sky DTO declarations and Mountain DTO aliases.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the DTO project cannot be derived or
/// rendered, or when a target cannot be compared or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let Project = crate::Derive::DTO::Derive::Surface::Fn::Fn(LandRoot).map_err(|Each| {
		let mut Message = String::from("dto: ");

		let _ = write!(Message, "{Each}");

		Enum::Manifest(Message)
	})?;

	let mut Changed = false;

	// Families with no cross-family imports render first, so an imported
	// family's declaration file exists before a dependent family is
	// type-checked.
	let mut Order:Vec<&Family_Model> = Project.Families.iter().collect();

	Order.sort_by_key(|Each| !Each.Imports.is_empty());

	for Family in Order {
		let Ts = super::RenderTs::Fn(LandRoot, Family)?;

		let Ts_Path = LandRoot.join(&Family.Outputs.Sky);

		let Rust = super::RenderRust::Fn(&Project, Family)?;

		let Rust_Path = LandRoot.join(&Family.Outputs.Mountain);

		let TsEmit = crate::Codegen::Engine::Emit::Write::Fn(
			&Ts_Path,
			&Ts,
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?;

		let RustEmit = crate::Codegen::Engine::Emit::Write::Fn(
			&Rust_Path,
			&Rust,
			super::Constants::Producer::Const,
			DryRun,
			None,
		)?;

		Changed |= TsEmit.Changed || RustEmit.Changed;
	}

	Ok(Changed)
}

use std::{
	fmt::Write as _,
	path::Path,
};

use crate::Derive::DTO::Model::Family_Model::Struct as Family_Model;
use crate::Runtime::Error::{Enum, Result::Type};
