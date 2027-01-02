//! # Test::Provenance::Manifest: manifest build, check, banner and catalog cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `AnnotatedDeclaredInputMatchesCleanedRecordedPath`,
//!   `CheckReportsStaleDriftedMissingAndHeaderFindings`,
//!   `HostedProvenanceParsesVersionedBanners`, `ManifestCoversEveryLedgerRow`,
//!   `ParallelManifestAndCheckMatchSequentialPasses`,
//!   `ProvenanceDomainIsCatalogued`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/AnnotatedDeclaredInputMatchesCleanedRecordedPath.rs"]
pub mod AnnotatedDeclaredInputMatchesCleanedRecordedPath;

#[path = "Manifest/CheckReportsStaleDriftedMissingAndHeaderFindings.rs"]
pub mod CheckReportsStaleDriftedMissingAndHeaderFindings;

#[path = "Manifest/HostedProvenanceParsesVersionedBanners.rs"]
pub mod HostedProvenanceParsesVersionedBanners;

#[path = "Manifest/ManifestCoversEveryLedgerRow.rs"]
pub mod ManifestCoversEveryLedgerRow;

#[path = "Manifest/ParallelManifestAndCheckMatchSequentialPasses.rs"]
pub mod ParallelManifestAndCheckMatchSequentialPasses;

#[path = "Manifest/ProvenanceDomainIsCatalogued.rs"]
pub mod ProvenanceDomainIsCatalogued;
