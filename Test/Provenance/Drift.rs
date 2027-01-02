//! # Test::Provenance::Drift: Drift declaration verification against store section certificate rows
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `DriftVerifyWithResolvesStoreSectionCertificateRows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Drift/DriftVerifyWithResolvesStoreSectionCertificateRows.rs"]
pub mod DriftVerifyWithResolvesStoreSectionCertificateRows;
