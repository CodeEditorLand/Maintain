//! # Test::DispatchRoutes::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Dispatch_Routes_Resolve`,
//!   `Macro_Rows_Are_Read_Structurally`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Dispatch_Routes_Resolve.rs"]
pub mod Dispatch_Routes_Resolve;

#[path = "Cases/Macro_Rows_Are_Read_Structurally.rs"]
pub mod Macro_Rows_Are_Read_Structurally;
