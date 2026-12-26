//! # Derive::Implementation::Record::Document::ModuleTree: One derived module tree and its Water coverage.
//!
//! ## Contract
//!
//! - `Struct`: One derived module tree and its Water coverage.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::Document`; the parent module
//!   owns the shared contract.

/// One derived module tree and its Water coverage.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// The module name.
	pub Module:String,

	/// The scanned directory.
	pub Directory:String,

	/// The surface family prefix.
	pub Family:String,

	/// The number of implemented surface files.
	pub Implemented:usize,

	/// The unique Water surface rows with no implemented file.
	pub Missing:usize,

	/// The unique Water rows for the family.
	pub WaterRows:usize,

	/// The static note for the tree.
	pub Note:String,
}

use serde::{Deserialize, Serialize};
