//! # RunSwitch::Variable: the environment variable names the run switches read
//!
//! ## Contract
//!
//! - `Schema index`: declares `DebugEnvironmentVariable`,
//!   `HotReloadEnvironmentVariable`, `LiveReloadPortEnvironmentVariable` and
//!   `WatchEnvironmentVariable`.
//! - `MUST` keep every variable name as its shipped literal.
//!
//! ## Limits
//!
//! - Declaration only: each child owns its own literal; every run reader names
//!   one of these modules instead of repeating the spelling.

pub mod DebugEnvironmentVariable;

pub mod HotReloadEnvironmentVariable;

pub mod LiveReloadPortEnvironmentVariable;

pub mod WatchEnvironmentVariable;
