//! # Derive::Implementation::Record::State::Candidate: One hand-authored declaration that could be derived procedurally.
//!
//! ## Contract
//!
//! - `Struct`: One hand-authored declaration that could be derived
//!   procedurally.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// One hand-authored declaration that could be derived procedurally.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// Stable candidate identifier.
	pub ID:String,

	/// The declaration's name.
	pub Declaration:String,

	/// The repository-relative path.
	pub Path:String,

	/// The row count the declaration carries.
	pub Rows:usize,

	/// The data the declaration could be derived from.
	pub DerivedFrom:Vec<String>,

	/// The derivation mechanism.
	pub Candidate:String,

	/// The owning agent or Element.
	pub Owner:String,

	/// The current status.
	pub Status:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
