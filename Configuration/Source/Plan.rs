//! # Plan: the frozen result of a resolution
//!
//! ## Contract
//!
//! - `Type`: an immutable plan: `Schema`, `Variant`, `Inputs` and `Selection`.
//! - `Write(Path, Variant, Inputs, Selection) -> Result<Type, Fault>`: sort
//!   inputs and selection by `ID`, dedup selection by `ID`, write pretty JSON
//!   plus a trailing newline, and return the plan.
//! - `Check(Path) -> Result<Type, Fault>`: read a plan and refuse a schema
//!   other than `Schema`.
//! - `MUST` write `Schema` and check it on read; a reader refuses an unknown
//!   shape (mechanism: `Fault::Schema`).
//! - `MUST` name each selection subject once: `Write` sorts and deduplicates by
//!   `ID`.
//! - Refuses a read, parse or write failure as `Fault::Read` / `Fault::Write`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not merge two plans or diff revisions; callers compare plans.
//! - Does not validate that `Variant` is non-empty or that `Inputs` contains
//!   distinct IDs.
//!
//! Because: a plan cannot go stale if it is never edited; a new revision is a
//! new file.

use std::{fmt, path::Path};

use serde::{Deserialize, Serialize};

/// The schema this module writes.
pub const Schema:&str = "Land.Plan/0";

/// One input the resolution read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {

	/// The input's key, pinned to the plan file's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// The digest of the input bytes.
	pub Digest:String,
}

/// One subject the plan selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Selection {

	/// The subject's key, pinned to the plan file's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// What is expected to be observed, or empty when nothing is expected yet.
	pub Digest:String,
}

/// A frozen resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// The schema this plan declares.
	pub Schema:String,

	/// The plan variant.
	pub Variant:String,

	/// The inputs the resolution read.
	pub Inputs:Vec<Input>,

	/// The subjects selected.
	pub Selection:Vec<Selection>,
}

/// Why a plan could not be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {

	/// The plan could not be serialised or written.
	Write(String),

	/// The plan could not be read or parsed.
	Read(String),

	/// The plan declared a schema other than `Schema`.
	Schema(String),
}

impl fmt::Display for Fault {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Write(Why) => write!(Form, "plan unwritable: {Why}"),

			Fault::Read(Why) => write!(Form, "plan unreadable: {Why}"),

			Fault::Schema(Found) => {
				write!(Form, "plan declares `{Found}`, not `{Schema}`")
			},
		}
	}
}

/// Write a plan, canonically ordered so two identical resolutions are one file.
///
/// # Errors
///
/// Returns `Fault::Write` when serialisation or writing the file fails.
pub fn Write(
	Path:&Path,

	Variant:&str,

	mut Inputs:Vec<Input>,

	mut Selection:Vec<Selection>,
) -> Result<Type, Fault> {

	Inputs.sort_by(|A, B| A.ID.cmp(&B.ID));

	Selection.sort_by(|A, B| A.ID.cmp(&B.ID));

	Selection.dedup_by(|A, B| A.ID == B.ID);

	let Plan = Type {
		Inputs,

		Schema:Schema.to_string(),

		Selection,

		Variant:Variant.to_string(),
	};

	let Text = serde_json::to_string_pretty(&Plan)
		.map_err(|Each| Fault::Write(format!("{Each}")))?;

	std::fs::write(Path, Text + "\n")
		.map_err(|Each| Fault::Write(format!("{}: {Each}", Path.display())))?;

	Ok(Plan)
}

/// Read a plan and check its schema.
///
/// # Errors
///
/// Returns `Fault::Read` when the file cannot be read or parsed, and
/// `Fault::Schema` when the declared schema is not `Schema`.
pub fn Check(Path:&Path) -> Result<Type, Fault> {

	let Text = std::fs::read_to_string(Path)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	let Plan:Type = serde_json::from_str(&Text)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	if Plan.Schema != Schema {
		return Err(Fault::Schema(Plan.Schema));
	}

	Ok(Plan)
}
