//! # Format::Rule::Blank::Rust::OpenBraceMaxDepth: The brace depth at which a `{` still earns a blank line.
//!
//! ## Contract
//!
//! - `Const`: The brace depth at which a `{` still earns a blank line.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// The brace depth at which a `{` still earns a blank line.
///
/// One covers `impl`, `enum` and `struct`; the `if`, `for` and `match`
/// bodies inside one are left alone. A `mod` body is fenced separately
/// because `rustfmt` does not re-collapse a blank line there.
pub const Const: usize = 1;
