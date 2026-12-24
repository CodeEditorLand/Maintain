//! # CLI::Run::Knowledge::Store: handlers that read or write the Knowledge store
//!
//! ## Contract
//!
//! - Declares the store handlers: `Ask`, `Claim`, `Console`, `Duplicates`,
//!   `Knowledge`, `Publish` and `Workaround`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Ask;

pub mod Claim;

pub mod Console;

pub mod Duplicates;

pub mod Knowledge;

pub mod Publish;

pub mod Workaround;
