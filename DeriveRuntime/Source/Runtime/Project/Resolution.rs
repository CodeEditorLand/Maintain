//! # DeriveRuntime::Runtime::Project::Resolution: does the cache satisfy a pin?
//!
//! ## Contract
//!
//! - `Struct`: one requirement on one architecture: `Requirement`, `Arch`,
//!   `Satisfied`, and `Actual` (what the cache holds under the requirement's
//!   major, if anything).
//! - `MUST` set `Satisfied` only when `Actual` equals `Requirement` exactly
//!   (mechanism: equality comparison in `Resolve::Fn`).
//!
//! ## Limits
//!
//! - Does not treat a newer or older patch as satisfying an exact pin.
//! - Does not compare more than one architecture; `Arch` names the one checked.
//!
//! Because: "Node 24 is vendored" and "Node 24.22.3 is vendored" are different
//! facts, and the difference is invisible while the cache is read by directory
//! name.

/// One requirement checked against one architecture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// The exact version required, without the leading `v`.
	pub Requirement:String,

	/// The architecture checked.
	pub Arch:String,

	/// Whether the cache holds exactly that version.
	pub Satisfied:bool,

	/// What the cache holds under the requirement's major, if anything.
	pub Actual:Option<String>,
}

use serde::{Deserialize, Serialize};
