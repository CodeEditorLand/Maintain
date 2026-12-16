//! # Run::Fallback::WatchEnvironmentVariable: the watch-mode switch
//!
//! ## What this is
//!
//! The variable that turns watch mode on or off for a run.
//!
//! ## What it refuses
//!
//! - A derived spelling: the value is the shipped literal.

/// The variable enabling watch mode.
pub const Const:&str = "WATCH";
