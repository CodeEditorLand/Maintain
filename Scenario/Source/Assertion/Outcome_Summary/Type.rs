//! # Scenario::Assertion::Outcome_Summary::Type: canonical Container row type
//!
//! ## Contract
//!
//! - `Type`: `Carrier::Row` of the `Outcome_Summary` Container kind.
//!
//! ## Limits
//!
//! - Alias only.

/// Canonical Container row for one Outcome_Summary.
pub type Type = Carrier::Row<Kind>;


use super::Kind::Kind;
