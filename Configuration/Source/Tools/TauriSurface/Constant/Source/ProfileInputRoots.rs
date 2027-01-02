//! # Tools::TauriSurface::Constant::Source::ProfileInputRoots: profile/feature inputs read by the per-profile projection. They are the same canonical inputs `FeatureMatrix::Derive` fingerprints for its profile rows (the knowledge counts do not affect the Tauri surface).
//!
//! ## Contract
//!
//! - `Const`: Profile/feature inputs read by the per-profile projection. They
//!   are the same canonical inputs `FeatureMatrix::Derive` fingerprints for its
//!   profile rows (the knowledge counts do not affect the Tauri surface).
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Profile/feature inputs read by the per-profile projection. They are the
/// same canonical inputs `FeatureMatrix::Derive` fingerprints for its profile
/// rows (the knowledge counts do not affect the Tauri surface).
pub(in crate::Tools::TauriSurface) const Const: &[&str] = &[
	".config/land/profiles.toml",
	Common::Profile::Layout::Build::GeneratedPairingsFile::Const,
	Common::Profile::Layout::Build::GeneratedProfileDescriptorsFile::Const,
	Common::Profile::Layout::Build::GeneratedProfilesDirectory::Const,
	"Element/Mountain/Cargo.toml",
	"Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs",
	"Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs",
];
