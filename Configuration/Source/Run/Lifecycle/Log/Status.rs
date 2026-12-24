//! # Run::Lifecycle::Log::Status: the banner and status lines of a run
//!
//! ## Contract
//!
//! - `Schema index`: declares `Header` (the run banner), `HotReload` (the
//!   hot-reload status line), `Warning` (the warning line) and `Watch` (the
//!   watch-mode status line).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Header;

pub mod HotReload;

pub mod Warning;

pub mod Watch;
