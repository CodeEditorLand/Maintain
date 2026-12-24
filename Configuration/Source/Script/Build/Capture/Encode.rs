//! # Script::Build::Capture::Encode: Encode leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `JSONAttributes`, `Post`, `Quote`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod JSONAttributes;

pub mod Post;

pub mod Quote;
