//! # Oracle::Scan::Corpus: every module a corpus scan reported
//!
//! ## Contract
//!
//! - `ScanCorpus`: every module a corpus scan reported, and every file it did
//!   not.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

pub mod Declarations;

pub mod Proxies;

/// Every module a corpus scan reported, and every file it did not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanCorpus {
	/// Where the bytes came from, as the source names itself.
	pub Origin: String,

	/// The source revision the corpus belongs to.
	pub Revision: String,

	/// The modules reported.
	pub Modules: Vec<Report>,

	/// Files that could not be read or parsed, with reasons.
	pub Skipped: Vec<Skip>,

	/// Files that are not source at all, counted by extension. A `.json` is
	/// not a module that failed; keeping it out of `Skipped` is what lets that
	/// list mean "these modules could not be read".
	pub Ignored: BBTreeMap<String, usize>,

	/// Open obligations the corpus does not resolve.
	pub Demands: Vec<String>,
}

/// Validates one ScanCorpus row: Origin is required.
pub fn Validate_ScanCorpus(Body: &ScanCorpus) -> Result<(), String> {
	if Body.Origin.trim().is_empty() {
		return Err(String::from("OracleScanCorpus: Origin is required"));
	}

	Ok(())
}

// Canonical OracleScanCorpus Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ScanCorpusKind,
	"OracleScanCorpus",
	ScanCorpus,
	Columns =
		["Origin", "Revision", "Modules", "Skipped", "Ignored", "Demands"],
	Validate = Validate_ScanCorpus
);

/// Canonical Container row for one ScanCorpus.
pub type ScanCorpusContainer = Carrier::Row<ScanCorpusKind>;

impl ScanCorpus {
	/// Wraps this ScanCorpus row as one canonical Container row.
	pub fn As_Container(&self) -> ScanCorpusContainer {
		ScanCorpusContainer::From_Body(
			format!("OracleScanCorpus:{}", self.Origin),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use serde::Serialize;

use crate::{
	Record::Report::RecordReportRow as Report,
	Scan::Skip::ScanSkip as Skip,
};
