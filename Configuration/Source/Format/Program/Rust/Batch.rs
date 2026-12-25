//! # Format::Program::Rust::Batch: How many files one `rustfmt` call receives.
//!
//! ## Contract
//!
//! - `Const`: How many files one `rustfmt` call receives.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::Rust`; the parent module owns the shared
//!   contract.

/// How many files one `rustfmt` call receives.
///
/// `rustfmt` is one process per call and its startup is most of the cost on a
/// tree this size, so a larger batch amortises it. Output is identical
/// because `rustfmt` formats each file independently.
pub const Const:usize = 200;
