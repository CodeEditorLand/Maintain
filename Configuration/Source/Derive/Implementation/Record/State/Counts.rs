//! # Derive::Implementation::Record::State::Counts: The derived counts.
//!
//! ## Contract
//!
//! - `Struct`: The derived counts.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// The derived counts.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// Total rows.
	pub Total:usize,

	/// Rows by state.
	pub ByState:BTreeMap<String, usize>,

	/// Rows by stage.
	pub ByStage:BTreeMap<String, usize>,

	/// Rows by kind.
	pub ByKind:BTreeMap<String, usize>,

	/// Rows by provider.
	pub ByProvider:BTreeMap<String, usize>,

	/// Rows whose owning path is in an active task scope.
	pub InFlight:usize,

	/// The table pins the ledger agrees with.
	pub Pins:BTreeMap<String, usize>,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
