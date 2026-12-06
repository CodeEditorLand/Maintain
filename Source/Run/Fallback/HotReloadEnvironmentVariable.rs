//! # Run::Fallback::HotReloadEnvironmentVariable: the hot-reload switch
//!
//! ## What this is
//!
//! The variable that turns hot reload on or off for a run.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The variable enabling hot reload.
pub const Const:&str = "HOT_RELOAD";
