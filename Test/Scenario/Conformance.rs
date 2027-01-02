//! # Test::Scenario::Conformance: conformance invariant and extension fixture cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Evaluates_Conformance_Effect_And_Exact_Identity_Invariants`,
//!   `Evaluates_Conformance_Invariants`,
//!   `Generates_The_Conformance_Extension_Text`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Conformance/Evaluates_Conformance_Effect_And_Exact_Identity_Invariants.rs"]
pub mod Evaluates_Conformance_Effect_And_Exact_Identity_Invariants;

#[path = "Conformance/Evaluates_Conformance_Invariants.rs"]
pub mod Evaluates_Conformance_Invariants;

#[path = "Conformance/Generates_The_Conformance_Extension_Text.rs"]
pub mod Generates_The_Conformance_Extension_Text;
