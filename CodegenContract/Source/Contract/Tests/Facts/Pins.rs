//! # Contract::Tests::Facts::Pins: drift-pin acceptance and rejection tests
//!
//! ## Contract
//!
//! - `Accept_Matching_Sources_And_Reject_Drift` proves `Facts::Check_Pins`
//!   reports one pass row per pin for matching upstream, emitted-key and
//!   Rust-DTO sources and one error row per pin when each drifts.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Accept_Matching_Sources_And_Reject_Drift;
