//! # Runtime::Walk::Skip::Build::Fn: build and tool directories no walk enters

/// Build and tool directories no walk enters.
pub const Const: &[&str] = &["Target", "target", "node_modules", ".git"];

/// Whether `Name` is a build or tool directory.
pub fn Fn(Name: &str) -> bool { Const.contains(&Name) }
