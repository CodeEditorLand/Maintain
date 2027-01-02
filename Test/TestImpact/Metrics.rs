//! # Test::TestImpact::Metrics: verification metrics, telemetry and emit cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL`,
//!   `Emit_Verification_Preserves_Stored_Pipeline_Row`,
//!   `Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Metrics/Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL.rs"]
pub mod Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL;

#[path = "Metrics/Emit_Verification_Preserves_Stored_Pipeline_Row.rs"]
pub mod Emit_Verification_Preserves_Stored_Pipeline_Row;

#[path = "Metrics/Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification.rs"]
pub mod Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification;
