//! # Test::Boundary::Scan: Scan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Deps_Of_Reports_Only_Forbidden_Dependencies`,
//!   `Package_Deps_Of_Reports_Only_Forbidden_Packages`,
//!   `Scan_Text_Matches_Whole_Filename_Tokens`,
//!   `Scan_Text_Refuses_Code_And_Skips_Comments`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scan/Deps_Of_Reports_Only_Forbidden_Dependencies.rs"]
pub mod Deps_Of_Reports_Only_Forbidden_Dependencies;

#[path = "Scan/Package_Deps_Of_Reports_Only_Forbidden_Packages.rs"]
pub mod Package_Deps_Of_Reports_Only_Forbidden_Packages;

#[path = "Scan/Scan_Text_Matches_Whole_Filename_Tokens.rs"]
pub mod Scan_Text_Matches_Whole_Filename_Tokens;

#[path = "Scan/Scan_Text_Refuses_Code_And_Skips_Comments.rs"]
pub mod Scan_Text_Refuses_Code_And_Skips_Comments;
