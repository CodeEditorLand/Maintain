//! # Derivation::Catalog::IDs: every registered domain id in catalog order
//!
//! ## Contract
//!
//! - `Fn() -> Vec<&'static str>`: the `ID` of every `Catalog::All` row in registry order.
//!
//! ## Limits
//!
//! - Derived from `All::Fn`; no second list.

/// Every registered domain id in catalog order.
pub fn Fn() -> Vec<&'static str> { super::All::Fn().iter().map(|Each| Each.ID).collect() }
