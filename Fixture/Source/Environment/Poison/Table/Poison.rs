//! # Fixture::Environment::Poison::Table::Poison: one row of the poison table: a named poison, its direction, the expected outcome and the function that applies and verifies it
//!
//! ## Contract
//!
//! - `TablePoison`: one row of the poison table: a named poison, its
//!   direction, the expected outcome and the function that applies and
//!   verifies it.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Poison::Table`; the parent module owns
//!   the shared contract.

/// One row of the poison table: a named poison, its direction, the expected
/// outcome and the function that applies and verifies it.
pub struct TablePoison {
	/// Stable row name.
	pub Name: &'static str,

	/// `semantic` (must be detected) or `cosmetic` (must not change facts).
	pub Kind: &'static str,

	/// `detected`, `refused` or `unchanged`.
	pub Expect: &'static str,

	/// Applies the poison to a scratch store (and source root) and returns
	/// `Ok(())` only when the expected outcome is observed.
	pub Apply: fn(&Path, &Path) -> Result<(), String>,
}

use std::path::Path;
