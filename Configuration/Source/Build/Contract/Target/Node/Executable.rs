//! # Build::Contract::Target::Node::Executable: the SideCar-vendored Node binary for the host

/// The host Node executable under the SideCar tree for one target triple and
/// version directory.
pub fn Fn(Root:&Path, Triple:&str, Version:&str) -> PathBuf {
	Root.join("Element/SideCar")
		.join(Triple)
		.join("NODE")
		.join(Version)
		.join(if cfg!(windows) { "node.exe" } else { "bin/node" })
}

use std::path::{Path, PathBuf};
