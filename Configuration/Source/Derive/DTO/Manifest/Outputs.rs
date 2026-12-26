//! # Derive::DTO::Manifest::Outputs: The generated output paths of one family.
//!
//! ## Contract
//!
//! - `Struct`: The generated output paths of one family.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The generated output paths of one family.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Sky TypeScript declaration path.
	pub Sky:String,

	/// Mountain Rust module path.
	pub Mountain:String,
}

use serde::Deserialize;
