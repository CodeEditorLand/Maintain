//! # Run::Values::Fallback::Switch::HotReloadEnvironmentVariable: the hot-reload switch
//!
//! ## Contract
//!
//! - `Const`: `"HOT_RELOAD"`, the variable that turns hot reload on or off for
//!   a run.
//!
//! ## Limits
//!
//! - Does not read or validate the variable; callers read the literal.

/// The variable enabling hot reload.
pub const Const:&str = "HOT_RELOAD";
