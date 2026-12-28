//! # Receipt::Write: observe a tree and write the receipt
//!
//! ## Contract
//!
//! - `Fn(Path, Subject, Variant, Tree, Verdict) -> Result<Type::Struct,
//!   Fault::Enum>`: observes every file under `Tree` via
//!   `Verify::Replay::Collect::Fn`, hashes it, sorts by `ID`, and writes the
//!   receipt.
//! - Refuses a tree that cannot be walked or read as `Fault::Enum::Tree` and a
//!   receipt that cannot be serialised or written as `Fault::Enum::Write`.
//!
//! ## Limits
//!
//! - Does not decide the verdict; the caller passes it.
//! - Does not walk with a different population than
//!   `Verify::Replay::Collect::Fn`.

/// Observe a tree and write the receipt.
///
/// The walk is `Verify::Replay::Collect::Fn`, so a receipt and a verification
/// compare the same population of files - two different walks would report a
/// difference that is an artefact of the walk.
///
/// # Errors
///
/// Returns `Fault::Enum::Tree` when the tree cannot be walked or a file read,
/// and `Fault::Enum::Write` when the receipt cannot be serialised or written.
pub fn Fn(
	Path:&Path,

	Subject:&str,

	Variant:&str,

	Tree:&Path,

	Verdict:&str,
) -> Result<Type::Struct, Fault::Enum> {

	let Files = Replay::Collect::Fn(Tree)
		.map_err(|Each| Fault::Enum::Tree(format!("{Each}")))?;

	// Every file's bytes and digest are its own, so the reads run on the pool.
	// The receipt's order comes from the sort below, not from the iteration, so
	// a parallel pass and a sequential one write the same document.
	let Done:Vec<Result<Observed::Struct, Fault::Enum>> = Files
		.into_iter()
		.collect::<Vec<_>>()
		.into_par_iter()
		.map(|(ID, At)| -> Result<Observed::Struct, Fault::Enum> {
			let Bytes = std::fs::read(&At).map_err(|Each| {
				Fault::Enum::Tree(format!("{}: {Each}", At.display()))
			})?;

			Ok(Observed::Struct {
				Digest:Digest::Type::Fn(&Bytes).Text().to_string(),

				ID,
			})
		})
		.collect();

	let mut Observed:Vec<Observed::Struct> = Vec::with_capacity(Done.len());

	for Each in Done {
		Observed.push(Each?);
	}

	Observed.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Receipt = Type::Struct {
		Observed,

		Schema:Schema::Const.to_string(),

		Subject:Subject.to_string(),

		Variant:Variant.to_string(),

		Verdict:Verdict.to_string(),
	};

	super::Persist::Fn(Path, &Receipt)
}

use std::path::Path;

use rayon::prelude::*;

use Identity::Digest;

use crate::Verify::Replay;

use super::{Fault, Observed, Schema, Type};
