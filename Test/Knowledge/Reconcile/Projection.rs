//! # Test::Knowledge::Reconcile::Projection: Projection cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `DriftedArtifact`, `ReplaceRemovesStaleRecords`, `UnverifiedArtifact`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DriftedArtifact;

pub mod ReplaceRemovesStaleRecords;

pub mod UnverifiedArtifact;
