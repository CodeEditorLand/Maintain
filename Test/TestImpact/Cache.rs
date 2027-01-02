//! # Test::TestImpact::Cache: cached pass outcome and shared ledger cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate`,
//!   `Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run`,
//!   `Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests`,
//!   `Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates`,
//!   `Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cache/Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate.rs"]
pub mod Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate;

#[path = "Cache/Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run.rs"]
pub mod Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run;

#[path = "Cache/Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests.rs"]
pub mod Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests;

#[path = "Cache/Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates.rs"]
pub mod Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates;

#[path = "Cache/Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change.rs"]
pub mod Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change;
