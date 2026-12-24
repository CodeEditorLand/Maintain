//! # Oracle::Scan::Corpus: every module a corpus scan reported
//!
//! ## Contract
//!
//! - `Struct`: every module a corpus scan reported, and every file it did not.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

pub mod Declarations;

pub mod Proxies;

/// Every module a corpus scan reported, and every file it did not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// Where the bytes came from, as the source names itself.
	pub Origin:String,

	/// The source revision the corpus belongs to.
	pub Revision:String,

	/// The modules reported.
	pub Modules:Vec<Report>,

	/// Files that could not be read or parsed, with reasons.
	pub Skipped:Vec<Skip>,

	/// Files that are not source at all, counted by extension. A `.json` is
	/// not a module that failed; keeping it out of `Skipped` is what lets that
	/// list mean "these modules could not be read".
	pub Ignored:BBTreeMap<String, usize>,

	/// Open obligations the corpus does not resolve.
	pub Demands:Vec<String>,
}

use bbtree::unsync::BBTreeMap;
use serde::Serialize;

use crate::Oracle::Record::Report::Struct as Report;
use crate::Oracle::Scan::Skip::Struct as Skip;
