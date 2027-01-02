//! # Test::StageCache::Codegen::Run::Batch: Codegen batch-verb stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored`, `CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored`, `CodegenTerminalRegistryPerFileBatchCachesColdWarmChangedAndRestored`, `CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Batch/CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored.rs"]
pub mod CodegenEndpointPerFileBatchCachesColdWarmChangedAndRestored;

#[path = "Batch/CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored.rs"]
pub mod CodegenDiagnosticRegistryPerFileVerbatimBatchCachesColdWarmChangedAndRestored;

#[path = "Batch/CodegenTerminalRegistryPerFileBatchCachesColdWarmChangedAndRestored.rs"]
pub mod CodegenTerminalRegistryPerFileBatchCachesColdWarmChangedAndRestored;

#[path = "Batch/CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged.rs"]
pub mod CodegenEnvironmentRegistryBatchVerbatimPrunesStaleAndRestoresChanged;
