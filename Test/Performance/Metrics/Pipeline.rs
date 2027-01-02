//! # Test::Performance::Metrics::Pipeline: metrics pipeline row and JSONL cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!
//!   `Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests`,
//!   `Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively`,
//!   `Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Pipeline/Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests.rs"]
pub mod Metrics_Pipeline_Row_Detail_Text_Keeps_Compact_Shard_Outcome_Without_Digests;

#[path = "Pipeline/Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively.rs"]
pub mod Metrics_Pipeline_Row_Text_Projects_Impact_And_Prune_Additively;

#[path = "Pipeline/Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce.rs"]
pub mod Pipeline_JSONL_Emits_Carried_ShardCertificateAndImpactLinesOnce;
