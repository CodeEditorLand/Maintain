//! # Receipt::Observed: one observed file
//!
//! ## Contract
//!
//! - `Struct`: one observed file: `ID` (serde `Id`) and `Digest`.
//! - `MUST` keep the persisted key spelling `Id` (mechanism: `#[serde(rename =
//!   "ID")]`).
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` and `Observe::Fn` sort by `ID`.

/// One observed file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The tree-relative path; the persisted receipt key keeps the `Id`
	/// spelling.
	#[serde(rename = "Id")]
	pub ID:String,

	/// The SHA-256 digest of the file's bytes.
	pub Digest:String,
}

use serde::{Deserialize, Serialize};
