//! # Derive::Implementation::Record::State::Completed: One completed change reflected by this ledger refresh.
//!
//! ## Contract
//!
//! - `Struct`: One completed change reflected by this ledger refresh.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module owns the shared contract.

use serde::{Deserialize, Serialize};

/// One completed change reflected by this ledger refresh.
#[derive(Clone, Serialize)]
pub struct Struct {
	/// The active change id.
	pub Task:String,

	/// What the completion changed in the ledger inputs.
	pub Note:String,
}
