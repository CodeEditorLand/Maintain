//! # DeriveDTO::DTO::Manifest::Outputs: The generated output paths of one family.
//!
//! ## Contract
//!
//! - `Struct`: The generated output paths of one family.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The generated output paths of one family.
#[derive(Debug, Clone, Copy)]
pub struct Struct {
	/// Sky TypeScript declaration path.
	pub Sky:&'static str,

	/// Mountain Rust module path.
	pub Mountain:&'static str,
}
