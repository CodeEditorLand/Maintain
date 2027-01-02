//! # Test::Validate::Impact: impact closure, prune budget and metrics projection tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `impact_and_prune_budget_json_jsonl_are_deterministic_and_trace_only_incomparable`,
//!   `impact_closure_counts_project_into_performance_selection_and_budgets`,
//!   `impact_closure_flows_into_validate_savings_json_and_summary`,
//!   `impact_closure_json_is_ready_for_validate_and_gate_report_extras`,
//!   `impact_plan_json_and_closure_lines_expose_closure_without_changing_selection`,
//!   `impact_selection_helpers_project_request_plan_and_full_closure`,
//!   `impact_selection_savings_reports_selected_and_total_counts`,
//!   `pipeline_emit_projects_prune_and_impact_into_metrics_budgets`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Impact/impact_and_prune_budget_json_jsonl_are_deterministic_and_trace_only_incomparable.rs"]
pub mod impact_and_prune_budget_json_jsonl_are_deterministic_and_trace_only_incomparable;

#[path = "Impact/impact_closure_counts_project_into_performance_selection_and_budgets.rs"]
pub mod impact_closure_counts_project_into_performance_selection_and_budgets;

#[path = "Impact/impact_closure_flows_into_validate_savings_json_and_summary.rs"]
pub mod impact_closure_flows_into_validate_savings_json_and_summary;

#[path = "Impact/impact_closure_json_is_ready_for_validate_and_gate_report_extras.rs"]
pub mod impact_closure_json_is_ready_for_validate_and_gate_report_extras;

#[path = "Impact/impact_plan_json_and_closure_lines_expose_closure_without_changing_selection.rs"]
pub mod impact_plan_json_and_closure_lines_expose_closure_without_changing_selection;

#[path = "Impact/impact_selection_helpers_project_request_plan_and_full_closure.rs"]
pub mod impact_selection_helpers_project_request_plan_and_full_closure;

#[path = "Impact/impact_selection_savings_reports_selected_and_total_counts.rs"]
pub mod impact_selection_savings_reports_selected_and_total_counts;

#[path = "Impact/pipeline_emit_projects_prune_and_impact_into_metrics_budgets.rs"]
pub mod pipeline_emit_projects_prune_and_impact_into_metrics_budgets;
