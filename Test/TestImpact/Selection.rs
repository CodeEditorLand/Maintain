//! # Test::TestImpact::Selection: incremental test selection plan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Full_And_Release_Run_Complete_Suites_Without_Caching`,
//!   `Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls`,
//!   `Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners`,
//!   `Vitest_Title_Selection_Passes_Escaped_Title_Pattern`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Selection/Full_And_Release_Run_Complete_Suites_Without_Caching.rs"]
pub mod Full_And_Release_Run_Complete_Suites_Without_Caching;

#[path = "Selection/Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls.rs"]
pub mod Selects_Only_Affected_Rust_Vitest_TypeScript_And_Negative_Controls;

#[path = "Selection/Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners.rs"]
pub mod Test_Impact_Plan_Print_Impact_Owner_Lines_Include_Closure_Owners;

#[path = "Selection/Vitest_Title_Selection_Passes_Escaped_Title_Pattern.rs"]
pub mod Vitest_Title_Selection_Passes_Escaped_Title_Pattern;
