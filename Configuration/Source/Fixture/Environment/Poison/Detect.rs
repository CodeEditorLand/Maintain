//! # Fixture::Environment::Poison::Detect: semantic poison transforms
//!
//! ## Contract
//!
//! - Category router: declares the semantic poison transforms leaves.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Poison_Empty_Channel_ID;

pub mod Poison_Line_Past_End;

pub mod Poison_Missing_Module;

pub mod Poison_Tamper_Row;

