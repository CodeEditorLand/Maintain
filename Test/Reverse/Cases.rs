//! # Test::Reverse::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Compact_Projections_Match_Derived_Rows`,
//!   `Policy_Section_Matches_Derived_Rows`,
//!   `Route_Facts_Are_Not_Parsed_From_Policy`, `Route_Facts_Derive`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Compact_Projections_Match_Derived_Rows.rs"]
pub mod Compact_Projections_Match_Derived_Rows;

#[path = "Cases/Policy_Section_Matches_Derived_Rows.rs"]
pub mod Policy_Section_Matches_Derived_Rows;

#[path = "Cases/Route_Facts_Are_Not_Parsed_From_Policy.rs"]
pub mod Route_Facts_Are_Not_Parsed_From_Policy;

#[path = "Cases/Route_Facts_Derive.rs"]
pub mod Route_Facts_Derive;
