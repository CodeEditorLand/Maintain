//! # Derive::Implementation::Record::State::Row: One implementation-state row.
//!
//! ## Contract
//!
//! - `Struct`: One implementation-state row.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// One implementation-state row.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// Stable row identifier.
	pub ID:String,

	/// The row kind (`Surface`, `Method`, `Handler`, `Claim`, `Route`,
	/// `TrackDomain`, `RelayMethod`, `Event`, `Channel`, `Fact` or `Proxy`).
	pub Kind:String,

	/// The derived implementation state.
	pub State:String,

	/// The row stage (`Authored`, `Derived` or `Generated`).
	pub Stage:String,

	/// The effective provider (`Native`, `Relay`, `Discard`, `Passthrough`,
	/// `Dispatch`, `IPC`, `Claim`, `Reverse`, `Sky`, `Fact`, `Proxy` or
	/// `None`).
	pub Provider:String,

	/// The owning Element.
	pub Owner:String,

	/// The repository-relative evidence path.
	pub Path:String,

	/// The evidence rows.
	pub Evidence:Vec<String>,

	/// Whether an active change owns the path.
	pub InFlight:bool,

	/// The active change id, empty when none.
	pub Task:String,
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
