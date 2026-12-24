//! # Run::Values::Fallback::Switch: the switches and default profile a run falls back to
//!
//! ## Contract
//!
//! - `Schema index`: declares `DebugEnvironmentVariable`,
//!   `HotReloadEnvironmentVariable`, `ProfileDefault` and
//!   `WatchEnvironmentVariable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DebugEnvironmentVariable;

pub mod HotReloadEnvironmentVariable;

pub mod ProfileDefault;

pub mod WatchEnvironmentVariable;
