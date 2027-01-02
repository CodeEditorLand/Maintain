//! # Test::StageCache::Codegen: codegen stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `DirectoryFence`, `Run`, `Waves`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Codegen/DirectoryFence.rs"]
pub mod DirectoryFence;

#[path = "Codegen/Run.rs"]
pub mod Run;

#[path = "Codegen/Waves.rs"]
pub mod Waves;
