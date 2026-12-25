//! # Test::Knowledge::Reconcile::Projection: Projection cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `DriftedArtifact`, `ReplaceRemovesStaleRecords`,
//!   `UnverifiedArtifact`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Projection/DriftedArtifact.rs"]
pub mod DriftedArtifact;

#[path = "Projection/ReplaceRemovesStaleRecords.rs"]
pub mod ReplaceRemovesStaleRecords;

#[path = "Projection/UnverifiedArtifact.rs"]
pub mod UnverifiedArtifact;
