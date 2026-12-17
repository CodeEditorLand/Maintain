//! # Resolve: the query that turns facts into a work queue
//!
//! ## What this is
//!
//! Reads a services fact and answers one question: which substitutable services
//! run on the node side and cost least to take over first.
//!
//! ## Why it exists
//!
//! The order in which VS Code is replaced must be derived, not chosen. Ranking
//! by `side = node` and fewest dependents is a fact about the tree, so it
//! belongs in a query rather than in a plan document somebody has to remember
//! to update.
//!
//! ## What it refuses
//!
//! - A fact with an unknown schema: a reader that guesses the shape is a reader
//!   that silently mis-reads one.
//! - A side other than `node`: `browser` and `unknown` are excluded, because a
//!   renderer service cannot be replaced by Rust without WASM and an unknown is
//!   not a pass.

use std::{fmt, path::Path};

use serde::Deserialize;

/// The fact schema this query reads.
pub const Schema:&str = "Land.Facts.Services/0";

/// The document a producer writes beside its output.
#[derive(Debug, Deserialize)]
pub struct Facts {
	pub Schema:String,

	#[serde(default)]
	pub Services:Vec<Service>,
}

/// One service, as the producer derived it.
#[derive(Debug, Deserialize)]
pub struct Service {
	/// The fact's own key, pinned to the producer's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	#[serde(default)]
	pub Symbol:String,

	#[serde(default)]
	pub Module:String,

	#[serde(default)]
	pub Side:String,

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
	pub Mechanism:String,

	#[serde(default)]
	pub Module:String,

	#[serde(default)]
	pub Key:String,

	#[serde(default)]
	pub Evidence:String,
}

/// One ranked candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
	pub ID:String,

	pub Symbol:String,

	pub Module:String,

	pub Dependents:usize,
}

/// Why a resolution could not be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
	Missing(String),

	Read(String),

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
pub fn Load(Path:&Path) -> Result<Facts, Fault> {
	if !Path.is_file() {
		return Err(Fault::Missing(Path.display().to_string()));
	}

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
pub fn Fn(Path:&Path) -> Result<Vec<Candidate>, Fault> {
	let Facts = Load(Path)?;

	let mut Out:Vec<Candidate> = Facts
		.Services
		.into_iter()
		.filter(|Each| Each.Side == "node")
		.map(|Each| {
			Candidate {
				ID:Each.ID,

				Symbol:Each.Symbol,

				Module:Each.Module,

				Dependents:Each.Dependents,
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
