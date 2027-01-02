//! # Test::Watch::Scenario: watch scenario outcome cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes`,
//!   `ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scenario/ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes.rs"]
pub mod ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes;

#[path = "Scenario/ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache.rs"]
pub mod ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache;
