//! # Format::Program::Rust::Budget: Maximum combined characters of file paths one `rustfmt` call receives.
//!
//! ## Contract
//!
//! - `Const`: Maximum combined characters of file paths one `rustfmt` call
//!   receives.
//!
//! ## Limits
//!
//! - One leaf of `Format::Program::Rust`; the parent module owns the shared
//!   contract.

/// Maximum combined characters of file paths one `rustfmt` call receives.
///
/// `rustfmt` resolves to a native `.exe` and is spawned directly, so the
/// command line is bounded by `CreateProcess`'s 32,767 characters; 30,000
/// leaves headroom for the resolved program path, the fixed flags and quoting.
pub const Const: usize = 30000;
