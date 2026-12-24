//! # Script::Build::Capture::Support: Support leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Allowed`, `Hex`, `TraceID`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Allowed;

pub mod Hex;

pub mod TraceID;
