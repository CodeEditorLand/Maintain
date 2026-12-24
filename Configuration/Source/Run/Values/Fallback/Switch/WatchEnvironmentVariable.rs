//! # Run::Values::Fallback::Switch::WatchEnvironmentVariable: the watch-mode switch
//!
//! ## Contract
//!
//! - `Const`: `"WATCH"`, the variable that turns watch mode on or off for a
//!   run.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling watch mode.
pub const Const:&str = "WATCH";
