//! # Format::Program::Shell::Batch: How many files one `shfmt` call receives.
//!
//! ## Contract
//!
//! - `Const`: How many files one `shfmt` call receives.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::Shell`; the parent module owns the shared
//!   contract.

/// How many files one `shfmt` call receives.
pub const Const: usize = 50;
