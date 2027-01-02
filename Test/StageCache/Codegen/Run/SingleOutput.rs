//! # Test::StageCache::Codegen::Run::SingleOutput: Codegen single-output stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted`, `CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted`, `CodegenTierSingleOutputCachesColdWarmTamperAndDeleted`, `CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "SingleOutput/CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted.rs"]
pub mod CodegenPathLayoutSingleOutputCachesColdWarmTamperAndDeleted;

#[path = "SingleOutput/CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted.rs"]
pub mod CodegenEnvironmentDescriptorSingleOutputCachesColdWarmTamperAndDeleted;

#[path = "SingleOutput/CodegenTierSingleOutputCachesColdWarmTamperAndDeleted.rs"]
pub mod CodegenTierSingleOutputCachesColdWarmTamperAndDeleted;

#[path = "SingleOutput/CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored.rs"]
pub mod CodegenURISchemeRegistryPerFileBatchCachesColdWarmChangedAndRestored;
