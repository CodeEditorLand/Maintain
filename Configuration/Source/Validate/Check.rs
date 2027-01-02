//! # Validate::Check: the static validator modules
//!
//! ## Contract
//!
//! - Declares one module per validator; each leaf owns its checks and
//!   diagnostics, and the ordered registry lives in `Registry::Validators::Fn`.
//! - Each module exposes `pub fn Run(&::ValidateModel::Options::Struct) ->
//!   ::ValidateModel::Report::Report` and is registered in
//!   `Validate::Registry`.
//!
//! ## Limits
//!
//! - Declaration-only router; each leaf owns its checks and diagnostics.

pub mod Boundary_Tokens;

pub mod Bundle_DCE;

pub mod Carrier_Knowledge;

pub mod Dependency_Pins;

pub mod Derivations;

pub mod DTO_Contracts;

pub mod Duplicate_Identity;

pub mod Fact_Derived_Keys;

pub mod Facts;

pub mod Functionality_Registry;

pub mod Generated_Projection_Freshness;

pub mod JSON_Boundary;

pub mod Knowledge_DCE_Parity;

pub mod MainThreadPolicy;

pub mod Object_Ownership;

pub mod Provenance;

pub mod Rest_CLI_Registry;

pub mod Surface_Descriptor;

pub mod Surface_Capability;

pub mod Runtime_Ts;

pub mod Shape_Exhaustiveness;

pub mod Stage_Descriptors;

pub mod Tauri_Config;
