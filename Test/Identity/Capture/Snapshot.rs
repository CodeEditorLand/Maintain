//! # Test::Identity::Capture::Snapshot: Snapshot cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ANameTheInventoryOmitsIsRefused`,
//!   `AnAbsentPathIsDeclaredAndNotWatched`, `SnapshotReadsThisCheckout`,
//!   `TheCompilerIsReadThroughTheSameLookup`,
//!   `TheInventoryDeclaresWhatTheCaptureReads`,
//!   `TheReaderAsksOnlyForTheDeclaredNames`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Snapshot/ANameTheInventoryOmitsIsRefused.rs"]
pub mod ANameTheInventoryOmitsIsRefused;

#[path = "Snapshot/AnAbsentPathIsDeclaredAndNotWatched.rs"]
pub mod AnAbsentPathIsDeclaredAndNotWatched;

#[path = "Snapshot/SnapshotReadsThisCheckout.rs"]
pub mod SnapshotReadsThisCheckout;

#[path = "Snapshot/TheCompilerIsReadThroughTheSameLookup.rs"]
pub mod TheCompilerIsReadThroughTheSameLookup;

#[path = "Snapshot/TheInventoryDeclaresWhatTheCaptureReads.rs"]
pub mod TheInventoryDeclaresWhatTheCaptureReads;

#[path = "Snapshot/TheReaderAsksOnlyForTheDeclaredNames.rs"]
pub mod TheReaderAsksOnlyForTheDeclaredNames;
