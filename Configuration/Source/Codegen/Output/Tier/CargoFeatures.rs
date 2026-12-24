//! # Codegen::Output::Tier::CargoFeatures: the tier-to-Cargo-feature mapping
//!
//! ## Contract
//!
//! - `Const`: the tier-to-Cargo-feature mapping: one row per capability value
//!   that enables a Cargo feature in a consumer crate
//!   (`Tier<Capability><Value>`).
//!
//! ## Limits
//!
//! - Empty: the tier values are runtime `Tier*` environment constants; none
//!   currently maps to a Cargo feature that gates code.

/// The tier-to-Cargo-feature mapping: one row per capability value that
/// enables a Cargo feature in a consumer crate (`Tier<Capability><Value>`).
///
/// Empty: the tier values are runtime `Tier*` environment constants; none
/// currently maps to a Cargo feature that gates code.
pub const Const:&[(&str, &str, &str)] = &[];
