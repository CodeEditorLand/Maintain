//! # Resolve: the query that turns facts into a work queue
//!
//! ## Contract
//!
//! - `Load(Path:&Path) -> Result<Facts, Fault>`: read and parse a services
//!   fact, refusing any `Schema` value other than `Land.Facts.Services/0`.
//! - `Fn(Path:&Path) -> Result<Vec<Candidate>, Fault>`: return the `Side ==
//!   "node"` services sorted by `Dependents` then `ID`.
//! - `MUST` read the schema from `Schema` and refuse any other (mechanism: `if
//!   Facts.Schema != Schema` -> `Fault::Schema`).
//! - `MUST NOT` include a side other than `node` (mechanism: `filter` on `Side
//!   == "node"`).
//! - Refuses a missing, unreadable or wrongly-schemed fact as `Fault::Missing`,
//!   `Fault::Read` or `Fault::Schema` (mechanism: `Result` via `Guard` and
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not use `Resolution` in ranking; the field is parsed only.
//! - Does not exclude a service that lacks a `Resolution`.
//! - Does not deduplicate candidates by `ID`.
//! - Does not include `browser` or unknown-side services.
//!
//! Because: the order in which VS Code is replaced is derived from the fact
//! tree, not chosen by a plan document somebody has to remember to update.

use std::{fmt, path::Path};

use serde::Deserialize;

/// The fact schema this query reads.
pub const Schema:&str = "Land.Facts.Services/0";

/// The document a producer writes beside its output.
#[derive(Debug, Deserialize)]
pub struct Facts {

	/// The schema identifier the document declares.
	pub Schema:String,

	/// The services the producer derived; empty when absent.
	#[serde(default)]
	pub Services:Vec<Service>,
}

/// One service, as the producer derived it.
#[derive(Debug, Deserialize)]
pub struct Service {

	/// The fact's own key, pinned to the producer's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// The symbol the service is exposed as; empty when absent.
	#[serde(default)]
	pub Symbol:String,

	/// The module that declares the service; empty when absent.
	#[serde(default)]
	pub Module:String,

	/// The side the service runs on, `node` or `browser`; empty when absent.
	#[serde(default)]
	pub Side:String,

	/// How many services depend on this one; zero when absent.
	#[serde(default)]
	pub Dependents:usize,

	/// How the container resolves it. Absent means the fact cannot become a
	/// record.
	#[serde(default)]
	pub Resolution:Option<Resolution>,
}

/// The mechanism a service is resolved by, as the fact declares it.
#[derive(Debug, Deserialize)]
pub struct Resolution {

	/// How the container resolves the service.
	pub Mechanism:String,

	/// The module the resolution is declared in; empty when absent.
	#[serde(default)]
	pub Module:String,

	/// The key the resolution is registered under; empty when absent.
	#[serde(default)]
	pub Key:String,

	/// The evidence the producer recorded for the resolution; empty when
	/// absent.
	#[serde(default)]
	pub Evidence:String,
}

/// One ranked candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {

	/// The fact's own key.
	pub ID:String,

	/// The symbol the service is exposed as.
	pub Symbol:String,

	/// The module that declares the service.
	pub Module:String,

	/// How many services depend on this one.
	pub Dependents:usize,
}

/// Why a resolution could not be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {

	/// The fact file does not exist; carries the path.
	Missing(String),

	/// The fact file cannot be read or parsed; carries the cause.
	Read(String),

	/// The fact declares another schema; carries the declared value.
	Schema(String),
}

impl fmt::Display for Fault {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Missing(At) => write!(Form, "fact absent: `{At}`"),

			Fault::Read(Why) => write!(Form, "fact unreadable: {Why}"),

			Fault::Schema(Found) => {
				write!(Form, "fact declares `{Found}`, not `{Schema}`")
			},
		}
	}
}

/// Read a services fact, without filtering or ranking.
///
/// Shared with `Receipt`: an observation that parsed the fact differently from
/// the resolution would compare two different populations and call it a match.
///
/// # Errors
///
/// Returns `Fault::Missing` when `Path` is not a file, `Fault::Read` when it
/// cannot be read or parsed, and `Fault::Schema` when the declared schema is
/// not `Schema`.
pub fn Load(Path:&Path) -> Result<Facts, Fault> {

	M!(Guard(Path.is_file(), Fault::Missing(Path.display().to_string())));

	let Text = std::fs::read_to_string(Path)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	let Facts:Facts = serde_json::from_str(&Text)
		.map_err(|Each| Fault::Read(format!("{}: {Each}", Path.display())))?;

	if Facts.Schema != Schema {
		return Err(Fault::Schema(Facts.Schema));
	}

	Ok(Facts)
}

/// Rank the node-side services by how little depends on them.
///
/// # Errors
///
/// Returns any `Fault` from `Load`.
pub fn Fn(Path:&Path) -> Result<Vec<Candidate>, Fault> {

	let Facts = Load(Path)?;

	let mut Out:Vec<Candidate> = Facts
		.Services
		.into_iter()
		.filter(|Each| Each.Side == "node")
		.map(|Each| {
			Candidate {
				Dependents:Each.Dependents,

				ID:Each.ID,

				Module:Each.Module,

				Symbol:Each.Symbol,
			}
		})
		.collect();

	// Fewest dependents first: a substitution needs least of the rest to
	// change.
	Out.sort_by(|A, B| {
		A.Dependents.cmp(&B.Dependents).then_with(|| A.ID.cmp(&B.ID))
	});

	Ok(Out)
}
