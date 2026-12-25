//! # Test::Identity::Capture::Values: Values cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ACargoValueIsNotWatchedButStillMovesTheKey`,
//!   `AMissingLockfileDegradesAndItsCreationMovesTheIdentity`,
//!   `CaptureIsStable`, `TheEmbeddedRecordIsTheSameIdentity`,
//!   `TheEvidenceIsReturned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Values/ACargoValueIsNotWatchedButStillMovesTheKey.rs"]
pub mod ACargoValueIsNotWatchedButStillMovesTheKey;

#[path = "Values/AMissingLockfileDegradesAndItsCreationMovesTheIdentity.rs"]
pub mod AMissingLockfileDegradesAndItsCreationMovesTheIdentity;

#[path = "Values/CaptureIsStable.rs"]
pub mod CaptureIsStable;

#[path = "Values/TheEmbeddedRecordIsTheSameIdentity.rs"]
pub mod TheEmbeddedRecordIsTheSameIdentity;

#[path = "Values/TheEvidenceIsReturned.rs"]
pub mod TheEvidenceIsReturned;
