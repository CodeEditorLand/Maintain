//! # Test::DTOManifest::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClassificationManifestCoversEverySerdeSite`,
//!   `FamilyManifestIsWellFormed`, `MappedCommonTargetsExist`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/ClassificationManifestCoversEverySerdeSite.rs"]
pub mod ClassificationManifestCoversEverySerdeSite;

#[path = "Manifest/FamilyManifestIsWellFormed.rs"]
pub mod FamilyManifestIsWellFormed;

#[path = "Manifest/MappedCommonTargetsExist.rs"]
pub mod MappedCommonTargetsExist;
