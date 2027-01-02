//! # Test::Performance::Metrics::Report: metrics report text, JSON, JSONL and store cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Metrics_Report_JSONL_Store_And_Gate_Regression`,
//!   `Metrics_Report_Text_Covers_CacheLayout_SidePass_SelectionImpact_ActiveShard_PackagePrune_Execution_And_PipelineStage`,
//!   `Metrics_Report_Text_Detail_Lines_Project_Remaining_Row_Subfields`,
//!   `Metrics_Report_Text_Rows_And_JSON_JSONL_Surfaces_Are_Consistent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Report/Metrics_Report_JSONL_Store_And_Gate_Regression.rs"]
pub mod Metrics_Report_JSONL_Store_And_Gate_Regression;

#[path = "Report/Metrics_Report_Text_Covers_CacheLayout_SidePass_SelectionImpact_ActiveShard_PackagePrune_Execution_And_PipelineStage.rs"]
pub mod Metrics_Report_Text_Covers_CacheLayout_SidePass_SelectionImpact_ActiveShard_PackagePrune_Execution_And_PipelineStage;

#[path = "Report/Metrics_Report_Text_Detail_Lines_Project_Remaining_Row_Subfields.rs"]
pub mod Metrics_Report_Text_Detail_Lines_Project_Remaining_Row_Subfields;

#[path = "Report/Metrics_Report_Text_Rows_And_JSON_JSONL_Surfaces_Are_Consistent.rs"]
pub mod Metrics_Report_Text_Rows_And_JSON_JSONL_Surfaces_Are_Consistent;
