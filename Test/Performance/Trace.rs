//! # Test::Performance::Trace: scenario, extension host and OTLP trace extraction cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Extension_Host_Log_Burst_Extraction_Computes_Star_Activation`,
//!   `Extension_Host_Log_Extraction_Computes_Max_Activation`,
//!   `OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads`,
//!   `Scenario_Step_Extraction_Reads_Passing_Report`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Trace/Extension_Host_Log_Burst_Extraction_Computes_Star_Activation.rs"]
pub mod Extension_Host_Log_Burst_Extraction_Computes_Star_Activation;

#[path = "Trace/Extension_Host_Log_Extraction_Computes_Max_Activation.rs"]
pub mod Extension_Host_Log_Extraction_Computes_Max_Activation;

#[path = "Trace/OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads.rs"]
pub mod OTLP_Span_And_Offset_Extraction_Reads_Trace_Payloads;

#[path = "Trace/Scenario_Step_Extraction_Reads_Passing_Report.rs"]
pub mod Scenario_Step_Extraction_Reads_Passing_Report;
