//! # Codegen::Generator::Identity::Constants: the Identity generator path and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `Head`, `Types`, `Mirrors`, `Rust`
//!   and `Destination`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Identity constants.

pub mod Destination;

pub mod Head;

pub mod Mirrors;

pub mod Producer;

pub mod Rust;

pub mod Types;
