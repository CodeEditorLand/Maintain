//! # Run::Values::Fallback::Port: the default ports a run falls back to
//!
//! ## Contract
//!
//! - `Schema index`: declares `DefaultDevServerPort` (the development-server
//!   port) and `DefaultLiveReloadPort` (the live-reload port).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DefaultDevServerPort;

pub mod DefaultLiveReloadPort;
