//! # Test::RelayTable::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fallback_Matches_RelayMethod`,
//!   `Method_Table_Resolves`, `Unknown_Key_Is_Reported`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Fallback_Matches_RelayMethod.rs"]
pub mod Fallback_Matches_RelayMethod;

#[path = "Cases/Method_Table_Resolves.rs"]
pub mod Method_Table_Resolves;

#[path = "Cases/Unknown_Key_Is_Reported.rs"]
pub mod Unknown_Key_Is_Reported;
