//! # CodegenTier::Output::Tier::CargoFeatures: compatibility adapter over the unified core
//!
//! ## Contract
//!
//! - `Rows()`: the tier/flag to Cargo feature rows `(Key, Value, Feature)` in
//!   the shape the FeatureMatrix reads, derived from the one canonical owner
//!   `FeatureCore::Registry::Tier::Feature_Rows::Fn()`.
//! - `Of(Lookup)`: the one derivation from a resolved environment to the Cargo
//!   features it selects, delegated to `FeatureCore::Registry::Tier::Feature_Of::Fn`
//!   (the mapping rows plus the truthy `MistDNS` flag). Both `Features::Fn`
//!   (the printed build environment) and the build driver's `CargoFeatures`
//!   publication read `Of`, so a flavor overlay that declares a tier cannot
//!   compile its implementation out.
//!
//! ## Limits
//!
//! - The mapping and the truthy-flag rule are owned by `FeatureCore::Registry`;
//!   this module keeps only the historical call shape.
//! - `ReactorBackend` and `DevLog` are selected by the profile composer, not by
//!   this adapter.

/// The flag-to-Cargo-feature mapping rows: `(Key, Value, Feature)`.
pub fn Rows() -> Vec<(&'static str, &'static str, &'static str)> {
	::FeatureCore::Registry::Tier::Feature_Rows::Fn()
		.iter()
		.map(|Row| (Row.Key, Row.Value, Row.Feature))
		.collect()
}

/// The Cargo features a resolved environment selects through the core
/// registry and the truthy `MistDNS` flag. Order follows the mapping rows,
/// then `MistDNS`; duplicates are dropped.
pub fn Of<'a>(Lookup: impl Fn(&str) -> Option<&'a str>) -> Vec<&'static str> {
	::FeatureCore::Registry::Tier::Feature_Of::Fn(Lookup)
}
