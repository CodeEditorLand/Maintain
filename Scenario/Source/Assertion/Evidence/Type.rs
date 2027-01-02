//! # Scenario::Assertion::Evidence::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: `Carrier::Row` of the `Evidence` Container kind.
//!
//! ## Limits
//!
//! - Alias only.

/// Canonical Container row for one Evidence.
pub type Type = Carrier::Row<Kind>;


use super::Kind::Kind;
