//! # Plan::Input: one input the resolution read
//!
//! ## Contract
//!
//! - `PlanInputRow`: one input the resolution read: `ID` (serde `ID`) and
//!   `Digest`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` orders by `ID`.

/// One input the resolution read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanInputRow {
	/// The input's key, pinned to the plan file's `ID` spelling.
	#[serde(rename = "ID")]
	pub ID: String,

	/// The digest of the input bytes.
	pub Digest: String,
}

use serde::{Deserialize, Serialize};
