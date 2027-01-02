//! # Derivation::Catalog::Missing::Version: empty version fallback
//!
//! ## Contract
//!
//! - `Fn`: the historical empty version for a row without behavior.
//!
//! ## Limits
//!
//! - Fallback only.

pub(crate) fn Fn() -> &'static str { "" }
