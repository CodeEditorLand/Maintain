//! # Run::Values::Fallback::Port::DefaultLiveReloadPort: the live-reload port
//!
//! ## Contract
//!
//! - `Const`: `3001u16`, the port a live-reload client connects to unless a
//!   caller states one.
//!
//! ## Limits
//!
//! - Does not bind or validate the port.

/// The port a live-reload client connects to.
pub const Const:u16 = 3001;
