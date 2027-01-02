//! # BuildTarget::Node::Executable: the SideCar-vendored Node binary for the host
//!
//! ## Contract
//!
//! - `Fn(Root, Triple, Version) -> PathBuf`: the host Node binary under
//!   `<Root>/Element/SideCar/<Triple>/NODE/<Version>`, using
//!   `Hosted::Platform::Node::Executable` (`bin/node` on Unix, `node.exe` on
//!   Windows).
//!
//! ## Limits
//!
//! - Path construction only; it does not check that the binary exists.

/// The host Node executable under the SideCar tree for one target triple and
/// version directory.
pub fn Fn(Root: &Path, Triple: &str, Version: &str) -> PathBuf {
	Hosted::Platform::Node::Executable::Fn(
		&Root.join("Element/SideCar").join(Triple).join("NODE"),

		Version,
	)
}

use std::path::{Path, PathBuf};
