//! # Test::Identity::Contract::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AProfileChangesTheKeyOfOneRecord`,
//!   `CoverageCannotBeCompletedWithoutADigest`,
//!   `CoverageSerialisesAsThePublishedDomainObject`,
//!   `DigestIsValidatedAtTheDecodingBoundary`, `DigestRejectsWhatIsNotADigest`,
//!   `SchemaRejectsWhatIsNotASchema`,
//!   `TheNamespaceNamesTheSchemaAndTheProfile`, `TheSchemaTwoVectorsReplay`,
//!   `TheSortedProfileReproducesTheRecordedVectors`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/AProfileChangesTheKeyOfOneRecord.rs"]
pub mod AProfileChangesTheKeyOfOneRecord;

#[path = "Cases/CoverageCannotBeCompletedWithoutADigest.rs"]
pub mod CoverageCannotBeCompletedWithoutADigest;

#[path = "Cases/CoverageSerialisesAsThePublishedDomainObject.rs"]
pub mod CoverageSerialisesAsThePublishedDomainObject;

#[path = "Cases/DigestIsValidatedAtTheDecodingBoundary.rs"]
pub mod DigestIsValidatedAtTheDecodingBoundary;

#[path = "Cases/DigestRejectsWhatIsNotADigest.rs"]
pub mod DigestRejectsWhatIsNotADigest;

#[path = "Cases/SchemaRejectsWhatIsNotASchema.rs"]
pub mod SchemaRejectsWhatIsNotASchema;

#[path = "Cases/TheNamespaceNamesTheSchemaAndTheProfile.rs"]
pub mod TheNamespaceNamesTheSchemaAndTheProfile;

#[path = "Cases/TheSchemaTwoVectorsReplay.rs"]
pub mod TheSchemaTwoVectorsReplay;

#[path = "Cases/TheSortedProfileReproducesTheRecordedVectors.rs"]
pub mod TheSortedProfileReproducesTheRecordedVectors;
