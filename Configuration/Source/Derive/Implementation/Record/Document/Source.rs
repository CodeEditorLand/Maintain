//! # Derive::Implementation::Record::Document::Source: One source table or fact the ledger reads.
//!
//! ## Contract
//!
//! - `Struct`: One source table or fact the ledger reads.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Document`; the parent module
//!   owns the shared contract.

/// One source table or fact the ledger reads.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// Stable source identifier.
	pub ID:String,

	/// The source family (`RestFact`, `WaterGenerated`, ...).
	pub Kind:String,

	/// The repository-relative path.
	pub Path:String,

	/// The row count read from the source.
	pub Rows:usize,

	/// What the ledger does with the source.
	pub Role:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
