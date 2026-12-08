//! # Derive::Runtime::Project::Resolution: does the cache satisfy a pin?
//!
//! ## What this is
//!
//! The answer for one requirement on one architecture: satisfied or not, and
//! what the cache actually holds.
//!
//! ## Why it exists
//!
//! "Node 24 is vendored" and "Node 24.22.3 is vendored" are different facts.
//! The difference is the whole of R23, and it is invisible while the cache is
//! read by directory name.
//!
//! ## What it refuses
//!
//! - A silent upgrade: a newer patch does not satisfy an exact pin.
//! - A silent downgrade: an older patch does not either.

use serde::{Deserialize, Serialize};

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
