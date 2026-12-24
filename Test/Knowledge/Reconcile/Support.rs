//! # Test::Knowledge::Reconcile::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Bytes`, `Plan`, `Projection`, `Receipt`, `Root`, `WriteArtifact`, `WriteFailedReceipt`, `WriteForeignReceipt`, `WriteLegacyReceipt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Bytes;

pub mod Plan;

pub mod Projection;

pub mod Receipt;

pub mod Root;

pub mod WriteArtifact;

pub mod WriteFailedReceipt;

pub mod WriteForeignReceipt;

pub mod WriteLegacyReceipt;
