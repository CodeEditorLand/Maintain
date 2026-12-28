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
	pub ByState:BBTreeMap<String, usize>,

	/// Rows by stage.
	pub ByStage:BBTreeMap<String, usize>,

	/// Rows by kind.
	pub ByKind:BBTreeMap<String, usize>,

	/// Rows by provider.
	pub ByProvider:BBTreeMap<String, usize>,

	/// Rows whose owning path is in an active task scope.
	pub InFlight:usize,

	/// The table pins the ledger agrees with.
	pub Pins:BBTreeMap<String, usize>,
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};
