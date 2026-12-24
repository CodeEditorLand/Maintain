//! # Plan::Input: one input the resolution read
//!
//! ## Contract
//!
//! - `Struct`: one input the resolution read: `ID` (serde `Id`) and `Digest`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` orders by `ID`.

use serde::{Deserialize, Serialize};

/// One input the resolution read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The input's key, pinned to the plan file's `Id` spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// The digest of the input bytes.
	pub Digest:String,
}
