//! # Test::Identity::Derivation::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `BuildIsTheVectorKey`,
//!   `CanonicalIsTheVectorBytes`, `CoverageIsInTheKey`,
//!   `EveryCaseIsADistinctBuild`, `EveryFieldMovesTheKey`,
//!   `FilesystemJoinsTheAddress`, `JSONCarriesTheFullKeyAndTheRecord`,
//!   `MinimalIsTheProductAndTheShortKey`, `OneRecordOneKey`,
//!   `QualifiedIsTheStandardAddress`, `ShortKeyNeverReplacesTheFullOne`,
//!   `TheIdentityProfileProducesTheEightPublishedKeys`,
//!   `UnresolvedCarriesNoDigest`, `VersionIsAShortProjection`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/BuildIsTheVectorKey.rs"]
pub mod BuildIsTheVectorKey;

#[path = "Cases/CanonicalIsTheVectorBytes.rs"]
pub mod CanonicalIsTheVectorBytes;

#[path = "Cases/CoverageIsInTheKey.rs"]
pub mod CoverageIsInTheKey;

#[path = "Cases/EveryCaseIsADistinctBuild.rs"]
pub mod EveryCaseIsADistinctBuild;

#[path = "Cases/EveryFieldMovesTheKey.rs"]
pub mod EveryFieldMovesTheKey;

#[path = "Cases/FilesystemJoinsTheAddress.rs"]
pub mod FilesystemJoinsTheAddress;

#[path = "Cases/JSONCarriesTheFullKeyAndTheRecord.rs"]
pub mod JSONCarriesTheFullKeyAndTheRecord;

#[path = "Cases/MinimalIsTheProductAndTheShortKey.rs"]
pub mod MinimalIsTheProductAndTheShortKey;

#[path = "Cases/OneRecordOneKey.rs"]
pub mod OneRecordOneKey;

#[path = "Cases/QualifiedIsTheStandardAddress.rs"]
pub mod QualifiedIsTheStandardAddress;

#[path = "Cases/ShortKeyNeverReplacesTheFullOne.rs"]
pub mod ShortKeyNeverReplacesTheFullOne;

#[path = "Cases/TheIdentityProfileProducesTheEightPublishedKeys.rs"]
pub mod TheIdentityProfileProducesTheEightPublishedKeys;

#[path = "Cases/UnresolvedCarriesNoDigest.rs"]
pub mod UnresolvedCarriesNoDigest;

#[path = "Cases/VersionIsAShortProjection.rs"]
pub mod VersionIsAShortProjection;
