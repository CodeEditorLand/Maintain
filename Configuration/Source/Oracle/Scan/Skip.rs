//! # Oracle::Scan::Skip: a file a corpus scan did not report
//!
//! ## Contract
//!
//! - `Struct`: a file a corpus scan did not report.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// A file a corpus scan did not report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {

	/// The path the source named.
	pub Path:String,

	/// Why the file was not reported.
	pub Reason:String,
}

use serde::Serialize;
