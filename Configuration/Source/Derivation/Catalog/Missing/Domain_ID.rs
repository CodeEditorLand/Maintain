//! # Derivation::Catalog::Missing::Domain_ID: empty domain id fallback
//!
//! ## Contract
//!
//! - `Fn`: the historical empty domain id for a row without behavior.
//!
//! ## Limits
//!
//! - Fallback only.

pub(crate) fn Fn() -> &'static str { "" }
