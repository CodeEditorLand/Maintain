//! # CLI::Run::Knowledge: store, loop and curation handlers
//!
//! ## Contract
//!
//! - Declares the knowledge subcategories: `Curation`, `Loop` and `Store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each child owns its
//!   handlers.

pub mod Curation;

pub mod Loop;

pub mod Store;
