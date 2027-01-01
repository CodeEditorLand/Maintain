//! # Format::Program::Python::Batch: How many files one `ruff` call receives.
//!
//! ## Contract
//!
//! - `Const`: How many files one `ruff` call receives.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::Python`; the parent module owns the shared
//!   contract.

/// How many files one `ruff` call receives.
pub const Const: usize = 100;
