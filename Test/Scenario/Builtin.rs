//! # Test::Scenario::Builtin: built-in and packaged conformance scenario definition cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Orders_The_Packaged_Conformance_Scenarios`, `Parses_Every_Builtin_Scenario`,
//!   `Parses_The_Conformance_Scenarios`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Builtin/Orders_The_Packaged_Conformance_Scenarios.rs"]
pub mod Orders_The_Packaged_Conformance_Scenarios;

#[path = "Builtin/Parses_Every_Builtin_Scenario.rs"]
pub mod Parses_Every_Builtin_Scenario;

#[path = "Builtin/Parses_The_Conformance_Scenarios.rs"]
pub mod Parses_The_Conformance_Scenarios;
