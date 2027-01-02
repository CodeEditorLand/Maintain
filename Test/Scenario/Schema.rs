//! # Test::Scenario::Schema: scenario and outcome schema artifact cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Emits_The_Outcome_Schema_Artifact`, `Emits_The_Scenario_Schema_Artifact`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Schema/Emits_The_Outcome_Schema_Artifact.rs"]
pub mod Emits_The_Outcome_Schema_Artifact;

#[path = "Schema/Emits_The_Scenario_Schema_Artifact.rs"]
pub mod Emits_The_Scenario_Schema_Artifact;
