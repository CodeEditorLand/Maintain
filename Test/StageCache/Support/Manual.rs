//! # Test::StageCache::Support::Manual: Manual fixture helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Repo_Root`, `Copy_File`, `Copy_Directory`, `Prepare_Manual_Root`, `Manual_Stage`, `Evict_Marker`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manual/Repo_Root.rs"]
pub mod Repo_Root;

#[path = "Manual/Copy_File.rs"]
pub mod Copy_File;

#[path = "Manual/Copy_Directory.rs"]
pub mod Copy_Directory;

#[path = "Manual/Prepare_Manual_Root.rs"]
pub mod Prepare_Manual_Root;

#[path = "Manual/Manual_Stage.rs"]
pub mod Manual_Stage;

#[path = "Manual/Evict_Marker.rs"]
pub mod Evict_Marker;
