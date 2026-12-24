//! # Codegen: the generators over the Land tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the codegen categories `Engine`, `Generator` and
//!   `Output`, and the top-level product and IPC mirror children `Product` and
//!   `Sync`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: `--DryRun` is honoured once in `Run`, and the compiler forces a
//! new generator to add an arm there instead of a second entry point.
//!
//! Schema index: `Codegen` declares the codegen context of the crate.

pub mod Engine;

pub mod Generator;

pub mod Output;

pub mod Product;

pub mod Sync;
