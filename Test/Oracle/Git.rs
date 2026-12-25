//! # Test::Oracle::Git: Git cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AShortRevisionIsRefusedByTheGitSource`,
//!   `GitSourceReadsThePinnedBlobNotTheWorkingTree`,
//!   `TheWholePinnedCheckoutIsScanned`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Git/AShortRevisionIsRefusedByTheGitSource.rs"]
pub mod AShortRevisionIsRefusedByTheGitSource;

#[path = "Git/GitSourceReadsThePinnedBlobNotTheWorkingTree.rs"]
pub mod GitSourceReadsThePinnedBlobNotTheWorkingTree;

#[path = "Git/TheWholePinnedCheckoutIsScanned.rs"]
pub mod TheWholePinnedCheckoutIsScanned;
