//! # Derivation::Catalog::Missing: fallback behavior for registry rows without an adapter
//!
//! ## Contract
//!
//! - Declares the five empty/error fallback leaves used by `Catalog::All::Fn`.
//!
//! ## Limits
//!
//! - Declaration-only router.

pub mod Run;

pub mod Emit;

pub mod Check;

pub mod Domain_ID;

pub mod Version;
