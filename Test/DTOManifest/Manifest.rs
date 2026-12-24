//! # Test::DTOManifest::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClassificationManifestCoversEverySerdeSite`, `FamilyManifestIsWellFormed`, `MappedCommonTargetsExist`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ClassificationManifestCoversEverySerdeSite;

pub mod FamilyManifestIsWellFormed;

pub mod MappedCommonTargetsExist;
