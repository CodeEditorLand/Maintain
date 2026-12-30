//! # Codegen::Generator::Services::Inspect: read names out of a `Services.d.ts` text
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `Interfaces` and `BagKeys` readers;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Inspect` declares the Services declaration readers.

pub mod BagKeys;

pub mod Interfaces;
