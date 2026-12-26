//! # Run::Values::Environment::Switch: the environment-driven switches
//!
//! ## Contract
//!
//! - `Schema index`: declares `Debug` (the debug flag), `HotReload` (the
//!   hot-reload switch) and `Watch` (the watch-mode switch).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Debug;

pub mod HotReload;

pub mod Watch;

pub mod Apply;
