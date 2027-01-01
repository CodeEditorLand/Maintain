//! # Resolve::Load: read a services fact, without filtering or ranking
//!
//! ## Contract
//!
//! - `Fn(Path:&Path) -> Result<Fact::ResolveFact, Fault::ResolveFaultEnum>`:
//!   reads and parses a services fact, refusing any `Schema` value other than
//!   `Schema::Const`.
//! - Refuses a missing, unreadable or wrongly-schemed fact as
//!   `Fault::ResolveFaultEnum::Missing`, `Fault::ResolveFaultEnum::Read` or
//!   `Fault::ResolveFaultEnum::Schema`.
//!
//! ## Limits
//!
//! - Shared with `Receipt`: an observation that parsed the fact differently
//!   from the resolution would compare two different populations and call it a
//!   match.

/// Read a services fact, without filtering or ranking.
///
/// Shared with `Receipt`: an observation that parsed the fact differently from
/// the resolution would compare two different populations and call it a match.
///
/// # Errors
///
/// Returns `Fault::ResolveFaultEnum::Missing` when `Path` is not a file,
/// `Fault::ResolveFaultEnum::Read` when it cannot be read or parsed, and
/// `Fault::ResolveFaultEnum::Schema` when the declared schema is not
/// `Schema::Const`.
pub fn Fn(Path: &Path) -> Result<Fact::ResolveFact, Fault::ResolveFaultEnum> {
	M!(Guard(
		Path.is_file(),
		Fault::ResolveFaultEnum::Missing(Path.display().to_string())
	));

	let Handle = std::fs::File::open(Path).map_err(|Each| {
		Fault::ResolveFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	let Fact: Fact::ResolveFact = serde_json::from_reader(
		std::io::BufReader::new(Handle),
	)
	.map_err(|Each| {
		Fault::ResolveFaultEnum::Read(format!("{}: {Each}", Path.display()))
	})?;

	if Fact.Schema != Schema::Const {
		return Err(Fault::ResolveFaultEnum::Schema(Fact.Schema));
	}

	Ok(Fact)
}

use std::path::Path;

use super::{Fact, Fault, Schema};
