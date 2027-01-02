//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests: unit tests of the MainThread protocol generator
//!
//! ## Contract
//!
//! - Pure in-memory tests of the contract validation, row derivation, text
//!   helpers and emitted-module source shape, mirroring the generator
//!   hierarchy.
//! - `Contract` owns the method-contract and payload validation tests, `Derive`
//!   the derived-row and text helper tests, `Fn` the emit-boundary source
//!   tests, `Render` the emitted module source tests and `Support` the shared
//!   sample fact and module source.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Contract;

pub mod Derive;

pub mod Fn;

pub mod Render;

pub mod Support;
