//! # Test::Identity::Capture::Snapshot: Snapshot cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ANameTheInventoryOmitsIsRefused`, `AnAbsentPathIsDeclaredAndNotWatched`, `SnapshotReadsThisCheckout`, `TheCompilerIsReadThroughTheSameLookup`, `TheInventoryDeclaresWhatTheCaptureReads`, `TheReaderAsksOnlyForTheDeclaredNames`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ANameTheInventoryOmitsIsRefused;

pub mod AnAbsentPathIsDeclaredAndNotWatched;

pub mod SnapshotReadsThisCheckout;

pub mod TheCompilerIsReadThroughTheSameLookup;

pub mod TheInventoryDeclaresWhatTheCaptureReads;

pub mod TheReaderAsksOnlyForTheDeclaredNames;
