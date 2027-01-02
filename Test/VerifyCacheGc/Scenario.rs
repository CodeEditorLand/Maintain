//! # Test::VerifyCacheGc::Scenario: scenario cache outcome and report-object retention cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!
//!   `Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting`,
//!   `Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed`,
//!   `Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept`,
//!   `Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained`,
//!   `Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scenario/Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting.rs"]
pub mod Malformed_Scenario_Slot_And_Leased_Corrupt_Row_Are_Healed_With_Failed_Accounting;

#[path = "Scenario/Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed.rs"]
pub mod Scenario_Foreign_Report_Payload_Is_Corrupt_And_Healed;

#[path = "Scenario/Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept.rs"]
pub mod Scenario_Leased_Two_Output_Row_Is_Retained_Then_Pruned_With_Object_Swept;

#[path = "Scenario/Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained.rs"]
pub mod Scenario_Two_Output_Rows_Are_Outcomes_Pruned_And_Report_Object_Retained;

#[path = "Scenario/Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap.rs"]
pub mod Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap;
