//! # Run::Values::Fallback::Port::DefaultDevServerPort: the development-server port
//!
//! ## Contract
//!
//! - `Const`: `3000u16`, the port a development server listens on unless a
//!   caller states one.
//!
//! ## Limits
//!
//! - Does not bind or validate the port.

/// The port a development server listens on.
pub const Const:u16 = 3000;
