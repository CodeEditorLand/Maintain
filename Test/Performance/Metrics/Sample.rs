//! # Test::Performance::Metrics::Sample: metrics trace and process sample cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Metrics_Process_Sample_Reads_SidePass_Shared_Summary`,
//!   `Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Sample/Metrics_Process_Sample_Reads_SidePass_Shared_Summary.rs"]
pub mod Metrics_Process_Sample_Reads_SidePass_Shared_Summary;

#[path = "Sample/Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip.rs"]
pub mod Metrics_Trace_File_Sample_And_JSON_Export_Round_Trip;
