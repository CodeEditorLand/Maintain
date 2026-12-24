//! # Test::Identity::Capture::Values: Values cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ACargoValueIsNotWatchedButStillMovesTheKey`, `AMissingLockfileDegradesAndItsCreationMovesTheIdentity`, `CaptureIsStable`, `TheEmbeddedRecordIsTheSameIdentity`, `TheEvidenceIsReturned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ACargoValueIsNotWatchedButStillMovesTheKey;

pub mod AMissingLockfileDegradesAndItsCreationMovesTheIdentity;

pub mod CaptureIsStable;

pub mod TheEmbeddedRecordIsTheSameIdentity;

pub mod TheEvidenceIsReturned;
