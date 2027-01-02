//! # Test::StageCache::Codegen::Run: Codegen run stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `PerFile`, `Batch`, `SingleOutput`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Run/PerFile.rs"]
pub mod PerFile;

#[path = "Run/Batch.rs"]
pub mod Batch;

#[path = "Run/SingleOutput.rs"]
pub mod SingleOutput;
