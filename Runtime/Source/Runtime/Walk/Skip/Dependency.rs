//! # Runtime::Walk::Skip::Dependency: vendored and documentation trees no walk enters

/// Vendored and documentation trees no walk enters.
pub const Const: &[&str] =
	&["Dependency", "Documentation", "Archive", "vendor"];

/// Whether `Name` is a vendored or documentation directory.
pub fn Fn(Name: &str) -> bool { Const.contains(&Name) }
