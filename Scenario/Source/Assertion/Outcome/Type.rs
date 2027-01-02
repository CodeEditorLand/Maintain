//! # Scenario::Assertion::Outcome::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: `Carrier::Row` of the `Outcome` Container kind.
//!
//! ## Limits
//!
//! - Alias only.

/// Canonical Container row for one Outcome.
pub type Type = Carrier::Row<Kind>;


use super::Kind::Kind;
