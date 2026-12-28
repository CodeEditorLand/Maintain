//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Stamp: one observed file's change stamp
//!
//! ## Contract
//!
//! - `Struct`: the byte length and last-modified time observed for one file.
//!
//! ## Limits
//!
//! - A stamp is a change detector, not a content digest: two writes that leave
//!   the same length and modification time are indistinguishable.

/// One observed file's change stamp.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {

	/// The file's byte length at the observation.
	pub Len:u64,

	/// The file's last-modified time, when the host reports one.
	pub Modified:Option<std::time::SystemTime>,
}
