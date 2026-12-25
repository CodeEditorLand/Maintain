//! # Test::Knowledge::Reconcile::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Bytes`, `Plan`, `Projection`, `Receipt`, `Root`,
//!   `WriteArtifact`, `WriteFailedReceipt`, `WriteForeignReceipt`,
//!   `WriteLegacyReceipt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Bytes.rs"]
pub mod Bytes;

#[path = "Support/Plan.rs"]
pub mod Plan;

#[path = "Support/Projection.rs"]
pub mod Projection;

#[path = "Support/Receipt.rs"]
pub mod Receipt;

#[path = "Support/Root.rs"]
pub mod Root;

#[path = "Support/WriteArtifact.rs"]
pub mod WriteArtifact;

#[path = "Support/WriteFailedReceipt.rs"]
pub mod WriteFailedReceipt;

#[path = "Support/WriteForeignReceipt.rs"]
pub mod WriteForeignReceipt;

#[path = "Support/WriteLegacyReceipt.rs"]
pub mod WriteLegacyReceipt;
