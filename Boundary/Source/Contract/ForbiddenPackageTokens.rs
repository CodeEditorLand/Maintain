//! # Boundary::Contract::ForbiddenPackageTokens: package-name segments refused
//!
//! ## Contract
//!
//! - `Const:[&str; 4]`: package-name segments no Element may depend on
//!   (`research`, `keys`, `water`, `driver`).
//!
//! ## Limits
//!
//! - A constant list; `Manifest::Forbidden_Package::Fn` reads it.

/// Package-name segments no Element may depend on.
pub const Const: [&str; 4] = ["research", "keys", "water", "driver"];
