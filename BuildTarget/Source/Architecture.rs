//! # BuildTarget::Architecture: one supported platform
//!
//! ## Contract
//!
//! - The triple, the human-readable name and the support flag of one platform
//!   a release can be built for.
//! - A release plan iterates the platforms it covers and prints a name beside
//!   each triple; keeping the three facts in one value means a plan cannot
//!   print a triple it does not support, or support a triple it cannot name.
//!
//! ## Limits
//!
//! - A derived triple: the string is Tauri's contract.
//! - A hidden support flag: `IsSupported` is stated per platform.
//! - A second table: `Target::Supported` builds them here.

/// One platform a release can target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildTargetArchitecture {
	/// The full Rust target triple.
	pub Triple: String,

	/// The human-readable platform name.
	pub Name: String,

	/// Whether a release build is supported on this platform.
	pub IsSupported: bool,
}
