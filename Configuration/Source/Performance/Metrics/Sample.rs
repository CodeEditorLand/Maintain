//! # Performance::Metrics::Sample: metrics sample inputs and builders
//!
//! ## Contract
//!
//! - `Schema index`: declares `Bind`, `Input`, `Process`, `Traces`,
//!   `Verification`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Bind;

pub mod Input;

pub mod Process;

pub mod Traces;

pub mod Verification;
