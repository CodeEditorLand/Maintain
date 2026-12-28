//! # Validate::Check: the ten static validators
//!
//! ## Contract
//!
//! - Declares one module per validator: `Profiles`, `Golden`, `Defines`,
//!   `Tauri_Config`, `DTO_Contracts`, `Runtime_Ts`, `Fact_Derived_Keys`,
//!   `Knowledge_DCE_Parity`, `Shared_Framework` and `Bundle_DCE`.
//! - Each module exposes `pub fn Run(&crate::Validate::Options::Struct) ->
//!   crate::Validate::Report::Report` and is registered in
//!   `Validate::Registry`.
//!
//! ## Limits
//!
//! - Declaration-only router; each leaf owns its checks and diagnostics.

pub mod Acronym_Naming;

pub mod Boundary_Tokens;

pub mod Bundle_DCE;

pub mod Certificate_Literals;

pub mod Defines;

pub mod Dependency_Graph;

pub mod Dependency_Pins;

pub mod Derivations;

pub mod DTO_Contracts;

pub mod Environment_Registry;

pub mod Fact_Derived_Keys;

pub mod Facts;

pub mod Generator_Scripts;

pub mod Golden;

pub mod Inventory_Drift;

pub mod JSON_Boundary;

pub mod Knowledge_DCE_Parity;

pub mod MainThreadPolicy;

pub mod Oxc_Facade;

pub mod Profiles;

pub mod Provenance;

pub mod Runtime_Ts;

pub mod Shared_Framework;

pub mod Silent_Failure;

pub mod Tauri_Config;

pub mod Test_Applicability;

pub mod Verification_Matrix;
