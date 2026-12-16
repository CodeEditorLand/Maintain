//! # Policy::Fallback::Providers
//!
//! ## What this is
//!
//! The default Land uses for the organisations that own the forks.
//!
//! ## Why it exists
//!
//! `Policy.json` is allowed to be partial, so every key it omits must still
//! resolve to the value Land has always behaved with. One file per default
//! keeps the value and the reason beside each other.
//!
//! ## What it refuses
//!
//! - A second default site: a verb that writes the value itself has moved a
//!   default out of this family.
//! - A dependency version: a version is a decision, never a default.

/// The organisations that own the forks in the chain.
pub const Const:[&str; 2] = ["CodeEditorLand", "tauri-apps"];
