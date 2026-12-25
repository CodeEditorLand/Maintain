//! # Test::Knowledge::SampledExtractorContract::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Files`, `IsTest`, `LandRoot`, `Literal_After`,
//!   `Manifest`, `Root`, `Sample`, `Upstream`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Files.rs"]
pub mod Files;

#[path = "Support/IsTest.rs"]
pub mod IsTest;

#[path = "Support/LandRoot.rs"]
pub mod LandRoot;

#[path = "Support/Literal_After.rs"]
pub mod Literal_After;

#[path = "Support/Manifest.rs"]
pub mod Manifest;

#[path = "Support/Root.rs"]
pub mod Root;

#[path = "Support/Sample.rs"]
pub mod Sample;

#[path = "Support/Upstream.rs"]
pub mod Upstream;
