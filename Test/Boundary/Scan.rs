//! # Test::Boundary::Scan: Scan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Deps_Of_Reports_Only_Forbidden_Dependencies`, `Package_Deps_Of_Reports_Only_Forbidden_Packages`, `Scan_Text_Refuses_Code_And_Skips_Comments`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Deps_Of_Reports_Only_Forbidden_Dependencies;

pub mod Package_Deps_Of_Reports_Only_Forbidden_Packages;

pub mod Scan_Text_Refuses_Code_And_Skips_Comments;
