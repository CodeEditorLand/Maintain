//! # Test::StageCache::Codegen::Run::PerFile: Codegen per-file run stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted`, `CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "PerFile/CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted.rs"]
pub mod CodegenRunPerFileSkipsUnchangedRewritesChangedAndRestoresDeleted;

#[path = "PerFile/CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting.rs"]
pub mod CodegenRunDeletesStaleOutputsAndDryRunReportsWithoutDeleting;
