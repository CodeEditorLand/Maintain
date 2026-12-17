//! # Plan: the frozen result of a resolution
//!
//! ## What this is
//!
//! An immutable, versioned document: which inputs were resolved, what was
//! selected, and the digest of each input. Written once per variant.
//!
//! ## Why it exists
//!
//! A plan cannot go stale if it is never edited: the query re-runs, a new plan
//! revision appears, and the diff between revisions is the work. Hand-editing a
//! plan makes it a declaration pretending to be a resolution.
//!
//! ## What it refuses
//!
//! - An unversioned plan: the schema is written and checked, so a reader
//!   refuses a shape it does not know instead of guessing.
//! - A selection with duplicate ids: a plan names each subject once, or the
//!   reconciliation reports a difference that does not exist.

use std::{fmt, path::Path};

use serde::{Deserialize, Serialize};

/// The schema this module writes.
pub const SCHEMA:&str = "Land.Plan/0";

/// One input the resolution read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
	/// The input's key, pinned to the plan file's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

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
	pub Schema:String,

	pub Variant:String,

	pub Inputs:Vec<Input>,

	pub Selection:Vec<Selection>,
}

/// Why a plan could not be written or read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
	Write(String),

	Read(String),

	Schema(String),
}

impl fmt::Display for Fault {
	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Write(Why) => write!(Form, "plan unwritable: {Why}"),

			Fault::Read(Why) => write!(Form, "plan unreadable: {Why}"),

			Fault::Schema(Found) => {
				write!(Form, "plan declares `{Found}`, not `{SCHEMA}`")
			},
		}
	}
}

/// Write a plan, canonically ordered so two identical resolutions are one file.
pub fn Write(
	Path:&Path,

	Variant:&str,

	mut Inputs:Vec<Input>,

	mut Selection:Vec<Selection>,
) -> Result<Type, Fault> {
	Inputs.sort_by(|A, B| A.Id.cmp(&B.Id));

	Selection.sort_by(|A, B| A.Id.cmp(&B.Id));

	Selection.dedup_by(|A, B| A.Id == B.Id);

	let Plan = Type {
		Schema:SCHEMA.to_string(),

		Variant:Variant.to_string(),

		Inputs,

		Selection,
	};

	let Text = serde_json::to_string_pretty(&Plan)
		.map_err(|Each| Fault::Write(format!("{Each}")))?;

	std::fs::write(Path, Text + "\n")
		.map_err(|Each| Fault::Write(format!("{}: {Each}", Path.display())))?;

	Ok(Plan)
}

/// Read a plan and check its schema.
pub fn Check(Path:&Path) -> Result<Type, Fault> {
	let Text = std::fs::read_to_string(Path)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	let Plan:Type = serde_json::from_str(&Text)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	if Plan.Schema != SCHEMA {
		return Err(Fault::Schema(Plan.Schema));
	}

	Ok(Plan)
}
