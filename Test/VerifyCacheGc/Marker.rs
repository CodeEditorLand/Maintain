//! # Test::VerifyCacheGc::Marker: marker stage and identity corruption cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!
//!   `Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays`,
//!   `Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted`,
//!   `Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Marker/Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays.rs"]
pub mod Invalid_Identity_Report_And_Scenario_Markers_Are_Corrupt_While_Gate_Section_Stays;

#[path = "Marker/Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted.rs"]
pub mod Invalid_Identity_Verification_Marker_Is_Corrupt_And_Evicted;

#[path = "Marker/Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes.rs"]
pub mod Tampered_Marker_Stage_Is_Rejected_By_Pass_Report_And_Scenario_Probes;
