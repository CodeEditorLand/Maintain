//! # Runtime::Walk::Skip::Dependency: vendored and documentation trees no walk enters

/// Vendored and documentation trees no walk enters.
pub fn Fn(Name:&str) -> bool {

	matches!(Name, "Dependency" | "Documentation" | "Archive")
}
