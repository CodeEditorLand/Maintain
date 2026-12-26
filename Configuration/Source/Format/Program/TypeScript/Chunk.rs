//! # Format::Program::TypeScript::Chunk: Split `Paths` into calls whose quoted path arguments fit `Budget::Const`.
//!
//! ## Contract
//!
//! - `Fn`: Split `Paths` into calls whose quoted path arguments fit
//!   `Budget::Const`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::TypeScript`; the parent module owns the
//!   shared contract.

/// Split `Paths` into calls whose quoted path arguments fit `Budget::Const`.
pub fn Fn(Paths:&[PathBuf]) -> Vec<Vec<PathBuf>> {

	let mut Calls:Vec<Vec<PathBuf>> = Vec::new();

	let mut Current:Vec<PathBuf> = Vec::new();

	let mut Used:usize = 0;

	for At in Paths.iter() {
		// Quoted argument plus the separating space.
		let Cost = At.display().to_string().len() + 3;

		if !Current.is_empty()

			&& Used + Cost > crate::Format::Program::TypeScript::Budget::Const
		{
			Calls.push(std::mem::take(&mut Current));

			Used = 0;
		}

		Used += Cost;

		Current.push(At.clone());
	}

	if !Current.is_empty() {
		Calls.push(Current);
	}

	Calls
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};
