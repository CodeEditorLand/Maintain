//! # Test::Identity::Contract::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AProfileChangesTheKeyOfOneRecord`, `CoverageCannotBeCompletedWithoutADigest`, `CoverageSerialisesAsThePublishedDomainObject`, `DigestIsValidatedAtTheDecodingBoundary`, `DigestRejectsWhatIsNotADigest`, `SchemaRejectsWhatIsNotASchema`, `TheNamespaceNamesTheSchemaAndTheProfile`, `TheSchemaTwoVectorsReplay`, `TheSortedProfileReproducesTheRecordedVectors`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AProfileChangesTheKeyOfOneRecord;

pub mod CoverageCannotBeCompletedWithoutADigest;

pub mod CoverageSerialisesAsThePublishedDomainObject;

pub mod DigestIsValidatedAtTheDecodingBoundary;

pub mod DigestRejectsWhatIsNotADigest;

pub mod SchemaRejectsWhatIsNotASchema;

pub mod TheNamespaceNamesTheSchemaAndTheProfile;

pub mod TheSchemaTwoVectorsReplay;

pub mod TheSortedProfileReproducesTheRecordedVectors;
