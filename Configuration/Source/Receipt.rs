//! # Receipt: what was actually observed
//!
//! ## Contract
//!
//! - `Schema`: the schema identifier `Land.Receipt/0`.
//! - `Write(Path, Subject, Variant, Tree, Verdict) -> Result<Type, Fault>`:
//!   observes every file under `Tree` via `Verify::Replay::Collect`, hashes it,
//!   sorts by `ID`, and writes the receipt.
//! - `Observe(Path, Subject, Variant, Tree, Facts) -> Result<Type, Fault>`:
//!   records each service ID from `Facts` with the digest of its module, or
//!   `"absent"`, sorted by `ID`, with verdict `"observed"`.
//! - `Show(Path) -> Result<Type, Fault>`: reads a receipt and checks its
//!   schema.
//! - `MUST` keep the persisted key spelling `ID` for `Observed::ID` (mechanism:
//!   `#[serde(rename = "Id")]`).
//! - Refuses a receipt whose schema differs from `Schema` (mechanism:
//!   `Fault::Schema` in `Show`).
//!
//! ## Limits
//!
//! - Does not decide the verdict for `Write`; the caller passes it (`Observe`
//!   records `"observed"`).
//! - Does not validate `Subject`, `Variant` or `Verdict` content.
//! - Does not walk with a different population than `Verify::Replay::Collect`.
//!
//! Because: a receipt and a verification must compare the same population of
//! files, or a difference could be an artefact of the walk.
//!
//! Cohesive mechanism: `Schema`, `Observed`, `Type`, `Fault`, `Write`,
//! `Observe` and `Show` form one receipt mechanism; the document shape and its
//! read/write operations share one contract.

use std::{fmt, path::Path};

use serde::{Deserialize, Serialize};

use rayon::prelude::*;

use Identity::Digest;

use crate::Verify::Replay;

/// The schema this module writes.
pub const Schema:&str = "Land.Receipt/0";

/// One observed file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observed {

	/// The tree-relative path; the persisted receipt key keeps the `ID`
	/// spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// The SHA-256 digest of the file's bytes.
	pub Digest:String,
}

/// One observation of one tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// The schema identifier, `Land.Receipt/0`.
	pub Schema:String,

	/// The tree or subject the receipt names.
	pub Subject:String,

	/// The product variant the observation belongs to.
	pub Variant:String,

	/// Every observed file, sorted by `ID`.
	pub Observed:Vec<Observed>,

	/// The verdict passed by the caller, or `observed` for a services
	/// receipt.
	pub Verdict:String,
}

/// Why a receipt could not be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {

	/// The receipt could not be written.
	Write(String),

	/// The receipt could not be read or parsed.
	Read(String),

	/// The receipt declared a different schema.
	Schema(String),

	/// The tree or facts could not be read.
	Tree(String),
}

impl fmt::Display for Fault {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Write(Why) => write!(Form, "receipt unwritable: {Why}"),

			Fault::Read(Why) => write!(Form, "receipt unreadable: {Why}"),

			Fault::Schema(Found) => {
				write!(Form, "receipt declares `{Found}`, not `{Schema}`")
			},

			Fault::Tree(Why) => write!(Form, "tree unreadable: {Why}"),
		}
	}
}

/// Observe a tree and write the receipt.
///
/// The walk is `Verify::Replay::Collect`, so a receipt and a verification
/// compare the same population of files - two different walks would report a
/// difference that is an artefact of the walk.
///
/// # Errors
///
/// Returns `Fault::Tree` when the tree cannot be walked or a file read, and
/// `Fault::Write` when the receipt cannot be serialised or written.
pub fn Write(
	Path:&Path,

	Subject:&str,

	Variant:&str,

	Tree:&Path,

	Verdict:&str,
) -> Result<Type, Fault> {

	let Files =
		Replay::Collect(Tree).map_err(|Each| Fault::Tree(format!("{Each}")))?;

	// Every file's bytes and digest are its own, so the reads run on the pool.
	// The receipt's order comes from the sort below, not from the iteration, so
	// a parallel pass and a sequential one write the same document.
	let Done:Vec<Result<Observed, Fault>> = Files
		.into_iter()
		.collect::<Vec<_>>()
		.into_par_iter()
		.map(|(ID, At)| -> Result<Observed, Fault> {
			let Bytes = std::fs::read(&At).map_err(|Each| {
				Fault::Tree(format!("{}: {Each}", At.display()))
			})?;

			Ok(Observed {
				Digest:Digest::Type::Fn(&Bytes).Text().to_string(),

				ID,
			})
		})
		.collect();

	let mut Observed:Vec<Observed> = Vec::with_capacity(Done.len());

	for Each in Done {
		Observed.push(Each?);
	}

	Observed.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Receipt = Type {
		Observed,

		Schema:Schema.to_string(),

		Subject:Subject.to_string(),

		Variant:Variant.to_string(),

		Verdict:Verdict.to_string(),
	};

	Persist(Path, &Receipt)
}

/// Observe a services fact: which services the tree actually implements, and
/// the digest of each one's module.
///
/// This is the receipt the substitution ladder compares against, because its
/// ids are service ids. A tree receipt's ids are file paths, and a plan over
/// services reconciled against it reports every row as missing - true, and
/// useless.
///
/// # Errors
///
/// Returns `Fault::Tree` when `Facts` cannot be loaded, and `Fault::Write`
/// when the receipt cannot be serialised or written.
pub fn Observe(
	Path:&Path,

	Subject:&str,

	Variant:&str,

	Tree:&Path,

	Facts:&Path,
) -> Result<Type, Fault> {

	let Facts = crate::Resolve::Load(Facts)
		.map_err(|Each| Fault::Tree(format!("{Each}")))?;

	let mut Observed = {
		let Eliminated:Vec<Observed> = Facts
			.Services
			.par_iter()
			.map(|Each| {
				let At = Tree.join(&Each.Module);

				Observed {
					Digest:match std::fs::read(&At) {
						Ok(Bytes) => {
							Digest::Type::Fn(&Bytes).Text().to_string()
						},

						// A service whose module is absent is recorded as
						// absent, not skipped: a row that vanishes is
						// indistinguishable from a row that passed.
						Err(_) => String::from("absent"),
					},
					ID:Each.ID.clone(),
				}
			})
			.collect();

		Eliminated
	};

	Observed.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Receipt = Type {
		Observed,

		Schema:Schema.to_string(),

		Subject:Subject.to_string(),

		Variant:Variant.to_string(),

		Verdict:String::from("observed"),
	};

	Persist(Path, &Receipt)
}

/// Write a receipt document, canonically.
fn Persist(Path:&Path, Receipt:&Type) -> Result<Type, Fault> {

	std::fs::write(
		Path,

		serde_json::to_string_pretty(Receipt)
			.map_err(|Each| Fault::Write(format!("{Each}")))?
			+ "\n",
	)
	.map_err(|Each| Fault::Write(format!("{}: {Each}", Path.display())))?;

	Ok(Receipt.clone())
}

/// Read a receipt and check its schema.
///
/// # Errors
///
/// Returns `Fault::Read` when the file cannot be read or parsed, and
/// `Fault::Schema` when its schema differs from `Schema`.
pub fn Show(Path:&Path) -> Result<Type, Fault> {

	let Text = std::fs::read_to_string(Path)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	let Receipt:Type = serde_json::from_str(&Text)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	if Receipt.Schema != Schema {
		return Err(Fault::Schema(Receipt.Schema));
	}

	Ok(Receipt)
}
