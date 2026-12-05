
//! # Update::Require::Status: what one entry reports when probed
//!
//! ## What this is
//!
//! The four facts one probe produces: the entry's name, the version the
//! program reported, whether it was found, and the installer this platform
//! would use.
//!
//! ## Why it exists
//!
//! The `Tools` verb answers one question per entry - is it here, and at what
//! version - and it answers it for a human who has to act. Keeping the
//! facts together means the report is one list instead of four parallel
//! ones, and the exit code is a count of the entries this type says are
//! absent.
//!
//! A status is a finding, never a decision: nothing here installs anything.
//!
//! ## What it refuses
//!
//! - A verdict without a subject: the name and the reason travel with it.
//! - A guessed version: an absent entry reports no version, not a default.
//! - Behaviour: the probe that fills this shape lives in `Tools`.

/// What one entry of the inventory reports when probed.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The name a maintainer knows the entry by, with its version if pinned.
	pub Name:String,

	/// The version the program reported, or empty when it is absent.
	pub Version:String,

	/// Whether the probe found the program.
	pub Present:bool,

	/// Why the update pass cannot run without it.
	pub Why:String,

	/// The install command for this platform, or empty for a manual step.
	pub Install:String,
}
