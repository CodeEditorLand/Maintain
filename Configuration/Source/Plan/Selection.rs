//! # Plan::Selection: one subject the plan selects
//!
//! ## Contract
//!
//! - `Struct`: one subject the plan selects: `ID` (serde `Id`) and `Digest`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` orders and deduplicates by `ID`.

use serde::{Deserialize, Serialize};

/// One subject the plan selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The subject's key, pinned to the plan file's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// What is expected to be observed, or empty when nothing is expected yet.
	pub Digest:String,
}
