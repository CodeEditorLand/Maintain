//! # DocumentationCore::Policy::Embedded: The policy compiled into the binary, used when the file is absent.
//!
//! ## Contract
//!
//! - `Const`: The policy compiled into the binary, used when the file is
//!   absent.
//!
//! ## Limits
//!
//! - One leaf of `DocumentationCore::Policy`; the parent module owns the shared
//!   contract.

/// The policy compiled into the binary, used when the file is absent.
pub const Const: &str = include_str!("../_headers");
