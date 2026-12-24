//! # CLI::Run::Inspect: parser and report handlers
//!
//! ## Contract
//!
//! - Declares the inspect subcategories: `Parser` (file parsers) and `Report`
//!   (tree summaries and gates).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each child owns its
//!   handlers.

pub mod Parser;

pub mod Report;
