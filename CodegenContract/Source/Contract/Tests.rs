//! # Contract::Tests: pure schema, render, pin and derived-row tests
//!
//! ## Contract
//!
//! - Pure in-memory tests of the authored schema, canonical digest, both
//!   renderers, invariants and the four pin checkers (using a temporary
//!   directory for sample authoritative files). They never write repository
//!   artifacts; freshness against the checked-in outputs is the one
//!   `Maintain.Codegen.DTO` domain/gate.
//! - `Derived` owns the typed cross-language-row publish test, `Facts` the
//!   schema-validation and drift-pin tests, `Render` the deterministic
//!   renderer, shared-module, invariant and parallel-render tests, and
//!   `Support` the shared sample outputs, temporary root, pin builder and
//!   authoritative fixture texts.
//!
//! ## Limits
//!
//! - The generated Rust module's serde round-trip tests run only when that
//!   module is compiled into a test target.
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Derived;

pub mod Facts;

pub mod Render;

pub mod Support;
