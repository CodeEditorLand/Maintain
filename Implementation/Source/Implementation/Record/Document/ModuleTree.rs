//! # Implementation::Record::Document::ModuleTree: One derived module tree and its surface coverage.
//!
//! ## Contract
//!
//! - `Struct`: One derived module tree and its surface coverage.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Document`; the parent module owns the
//!   shared contract.

/// One derived module tree and its surface coverage.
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

	/// The unique surface rows with no implemented file.
	pub Missing:usize,

	/// The unique surface rows for the family.
	pub SurfaceRows:usize,

	/// The static note for the tree.
	pub Note:String,
}

use serde::{Deserialize, Serialize};
