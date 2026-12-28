//! # Derive::Implementation::Record::State::Flight: One active change and the paths it owns.
//!
//! ## Contract
//!
//! - `Struct`: One active change and the paths it owns.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// One active change and the paths it owns.
#[derive(Clone, Serialize, Deserialize)]
pub struct Struct {

	/// The active change id.
	pub Task:String,

	/// The agent owning the task.
	pub Agent:String,

	/// The task state.
	pub State:String,

	/// The repository-relative write scopes.
	pub Scope:Vec<String>,

	/// The ledger areas the task affects.
	pub Affects:Vec<String>,
}

use serde::{Deserialize, Serialize};
