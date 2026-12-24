//! # Test::Oracle::Git: Git cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AShortRevisionIsRefusedByTheGitSource`, `GitSourceReadsThePinnedBlobNotTheWorkingTree`, `TheWholePinnedCheckoutIsScanned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AShortRevisionIsRefusedByTheGitSource;

pub mod GitSourceReadsThePinnedBlobNotTheWorkingTree;

pub mod TheWholePinnedCheckoutIsScanned;
