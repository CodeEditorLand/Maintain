//! # Policy::Fallback::Registry::Provider: the default fork organisations
//!
//! ## Contract
//!
//! - `Const`: `["CodeEditorLand", "tauri-apps"]`, the default for
//!   `registry.providers`: the organisations that own the forks in the chain.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The organisations that own the forks in the chain.
pub const Const: [&str; 2] = ["CodeEditorLand", "tauri-apps"];
