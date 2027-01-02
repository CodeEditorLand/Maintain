//! # Configuration::Profile::CLI::Inspect: Inspect category
//!
//! ## Contract
//!
//! - Category router: declares the leaves of `Inspect`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Show;

pub mod Validate;

pub mod Resolve;

pub mod Command;

pub mod Dispatch;
