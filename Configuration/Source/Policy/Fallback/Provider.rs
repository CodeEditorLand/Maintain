//! # Policy::Fallback::Provider: the default fork organisations
//!
//! ## Contract
//!
//! - `Const`: `["CodeEditorLand", "tauri-apps"]`, the default for
//!   `registry.providers`: the organisations that own the forks in the chain.
//! - `MUST` be the one default for that key: `Policy::Load::Base` reads it when
//!   `Policy.json` omits the key.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: `Policy.json` is allowed to be partial, so an omitted key must
//! still resolve to the value Land has always used.

/// The organisations that own the forks in the chain.
pub const Const:[&str; 2] = ["CodeEditorLand", "tauri-apps"];
