//! # Documentation::Render::Outcome: One tree's finished build: its name, its exit code and its own output.
//!
//! ## Contract
//!
//! - `Struct`: One tree's finished build: its name, its exit code and its own
//!   output.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// One tree's finished build: its name, its exit code and its own output.
pub struct Struct {
	pub(super) Name:String,

	pub(super) Code:i32,

	pub(super) Stdout:String,

	pub(super) Stderr:String,
}
