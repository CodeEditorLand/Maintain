//! # Format::Rule::LineEnding::Span: How many leading bytes are inspected before a file is called binary.
//!
//! ## Contract
//!
//! - `Const`: How many leading bytes are inspected before a file is called
//!   binary.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::LineEnding`; the parent module owns the shared
//!   contract.

/// How many leading bytes are inspected before a file is called binary.
pub const Const: usize = 8000;
