//! # Update::Inventory::Require::Status: what one entry reports when probed
//!
//! ## Contract
//!
//! - `RequireStatusRow`: the five facts one probe reports: `Name`, `Version`,
//!   `Present`, `Why` and `Install`.
//! - `MUST` keep `Name` as the name a maintainer knows the entry by, with its
//!   version suffix when the entry is a pinned package (mechanism:
//!   `Update::Inventory::Tool::Inventory::Inspect::Fn` formats packages as
//!   `<Name>@<Version>`).
//! - `MUST NOT` guess a version: an absent entry carries an empty `Version`
//!   (mechanism: `Update::Inventory::Tool::Check::Probe::Fn` assigns
//!   `String::new()` when absent).
//! - `MUST NOT` decide or install: the fields report a finding only (mechanism:
//!   the type has no methods and no side effects).
//!
//! ## Limits
//!
//! - Declaration only: the probe that fills this shape lives in
//!   `Update::Inventory::Tool`; nothing here runs a program.
//! - Does not validate that `Install` names a runnable command; an empty string
//!   marks a manual step.

/// What one entry of the inventory reports when probed.
#[derive(Debug, Clone)]
pub struct RequireStatusRow {
	/// The name a maintainer knows the entry by, with its version if pinned.
	pub Name: String,

	/// The version the program reported, or empty when it is absent.
	pub Version: String,

	/// Whether the probe found the program.
	pub Present: bool,

	/// Why the update pass cannot run without it.
	pub Why: String,

	/// The install command for this platform, or empty for a manual step.
	pub Install: String,
}
