//! # FeatureCore::Registry::Reactor::Not_Umbrella: Reactor slices outside the umbrella
//!
//! ## Contract
//!
//! - `Const`: declared `Reactor*` slices that gate code but are intentionally not
//!   `ReactorBackend` members yet.
//!
//! ## Limits
//!
//! - Empty today: every declared Mountain `Reactor*` slice is an umbrella member.

/// Declared `Reactor*` slices that gate code but are intentionally not
/// `ReactorBackend` members yet. Empty: every declared Mountain `Reactor*`
/// slice is an umbrella member; the list stays as the registry's explicit
/// classification point for any future slice that must remain opt-in.
pub const Const: &[&str] = &[];
