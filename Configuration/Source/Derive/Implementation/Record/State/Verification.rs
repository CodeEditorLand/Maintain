//! # Derive::Implementation::Record::State::Verification: The static verification record.
//!
//! ## Contract
//!
//! - `Struct`: The static verification record.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Record::State`; the parent module
//!   owns the shared contract.

/// The static verification record.
#[derive(Clone, Serialize)]
pub struct Struct {

	/// The verification mode.
	pub Mode:String,

	/// The sources re-read and cross-checked.
	pub Checked:Vec<String>,

	/// The static findings.
	pub Findings:Vec<String>,
}

use serde::{Deserialize, Serialize};
