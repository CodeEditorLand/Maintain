//! # Derivation::Catalog::Validate: structural and cross-table registry validation
//!
//! ## Contract
//!
//! - `Fn() -> Vec<Finding>`: delegates to `Registry::Drift::Validate::Fn()`.
//!
//! ## Limits
//!
//! - Read-only; registry drift checks own the findings.

/// Structural and cross-table validation of the registry; delegates to
/// `Registry::Drift::Validate::Fn()`.
pub fn Fn() -> Vec<Finding> { crate::Registry::Drift::Validate::Fn() }

use Hosted::Derivation::Finding;
