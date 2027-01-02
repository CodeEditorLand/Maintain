//! # Test::Scenario::Runner: runner selftest, negative control and extension-suite launch cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Resolves_Extension_Suite_Launch_Arguments`,
//!   `Runs_The_No_Launch_Selftest_Scenario`,
//!   `Runs_The_Typed_Assertion_Negative_Control`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Runner/Resolves_Extension_Suite_Launch_Arguments.rs"]
pub mod Resolves_Extension_Suite_Launch_Arguments;

#[path = "Runner/Runs_The_No_Launch_Selftest_Scenario.rs"]
pub mod Runs_The_No_Launch_Selftest_Scenario;

#[path = "Runner/Runs_The_Typed_Assertion_Negative_Control.rs"]
pub mod Runs_The_Typed_Assertion_Negative_Control;
