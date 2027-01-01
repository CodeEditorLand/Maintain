//! # Manifest::Cargo::Scan::Quote: The double quote a TOML string value is wrapped in.
//!
//! ## Contract
//!
//! - `Const`: The double quote a TOML string value is wrapped in.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The double quote a TOML string value is wrapped in.
///
/// Named once here because four scanners below have to recognise it.
pub const Const: char = '\u{22}';
