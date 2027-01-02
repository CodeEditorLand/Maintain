//! # BuildTarget::Node::Installed: the SideCar Node majors provisioned for the host
//!
//! ## Contract
//!
//! - `Fn(Root, Triple) -> Vec<u32>`: the numeric Node majors installed under
//!   `<Root>/Element/SideCar/<Triple>/NODE`, sorted ascending, scanned by
//!   `Hosted::Platform::Node::Installed`.
//!
//! ## Limits
//!
//! - A major counts only when its directory holds the host Node executable; a
//!   non-numeric directory is ignored.

/// The numeric Node majors installed under `Element/SideCar/<triple>/NODE`,
/// sorted ascending. A major counts only when its directory holds the host
/// Node executable; a non-numeric directory is ignored.
pub fn Fn(Root: &Path, Triple: &str) -> Vec<u32> {
	Hosted::Platform::Node::Installed::Fn(
		&Root.join("Element/SideCar").join(Triple).join("NODE"),
	)
}

use std::path::Path;
