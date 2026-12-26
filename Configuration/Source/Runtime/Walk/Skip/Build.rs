//! # Runtime::Walk::Skip::Build::Fn: build and tool directories no walk enters

/// Build and tool directories no walk enters.
pub fn Fn(Name:&str) -> bool {

	matches!(Name, "Target" | "target" | "node_modules" | ".git")
}
