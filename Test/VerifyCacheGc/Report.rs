//! # Test::VerifyCacheGc::Report: report recording, retention and healing cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects`,
//!   `Record_Report_Refuses_Error_Reports_And_Records_Passing_Reports`,
//!   `Stage_Cache_Collect_With_Dead_And_Virtual_Report_Retention_Work`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Report/Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects.rs"]
pub mod Generic_Report_Rows_Heal_Missing_HashCorrupt_And_Leased_Objects;

#[path = "Report/Record_Report_Refuses_Error_Reports_And_Records_Passing_Reports.rs"]
pub mod Record_Report_Refuses_Error_Reports_And_Records_Passing_Reports;

#[path = "Report/Stage_Cache_Collect_With_Dead_And_Virtual_Report_Retention_Work.rs"]
pub mod Stage_Cache_Collect_With_Dead_And_Virtual_Report_Retention_Work;
