//! # Test::Performance::Stage: Hosted Stage budget and trace round-trip cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Report_Round_Trips_Through_Hosted_Stage_Budget`,
//!   `Stage_Trace_Round_Trips_Through_Hosted_Stage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Stage/Report_Round_Trips_Through_Hosted_Stage_Budget.rs"]
pub mod Report_Round_Trips_Through_Hosted_Stage_Budget;

#[path = "Stage/Stage_Trace_Round_Trips_Through_Hosted_Stage.rs"]
pub mod Stage_Trace_Round_Trips_Through_Hosted_Stage;
