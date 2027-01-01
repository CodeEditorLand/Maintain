//! # Update::Planning::Plan::Run::Outcome: the record of carrying one plan out
//!
//! ## Contract
//!
//! - `RunOutcomeRowType`: what one apply run ran, wrote, skipped and failed on,
//!   in the plan's own terms.
//! - `MUST` name the first command that stopped the run in `Failed` (mechanism:
//!   `Option<String>` set by `Apply::Run`).
//! - `MUST` record each skipped write with its reason in `Skipped` (mechanism:
//!   `Vec<String>`).
//!
//! ## Limits
//!
//! - Does not turn a non-zero command exit into an error; the code is reported
//!   through `Failed`.
//! - Nothing at this level: declaration file; `Apply` fills the four fields.

/// What one apply run ran, wrote, skipped and failed on.
#[derive(Debug, Clone)]
pub struct RunOutcomeRowType {
	/// The commands that finished successfully, in the order they ran.
	pub Ran: Vec<String>,

	/// The writes that changed a file, named by file and version.
	pub Written: Vec<String>,

	/// The writes that could not land, and why.
	pub Skipped: Vec<String>,

	/// The command that stopped the run, or none when every one succeeded.
	pub Failed: Option<String>,
}
