//! # Validate::Check: the ten static validators
//!
//! ## Contract
//!
//! - Declares one module per validator: `Profiles`, `Golden`, `Defines`,
//!   `Tauri_Config`, `Dto_Contracts`, `Runtime_Ts`, `Fact_Derived_Keys`,
//!   `Knowledge_Dce_Parity`, `Shared_Framework` and `Bundle_Dce`.
//! - Each module exposes `pub fn Run(&crate::Validate::Options::Struct) ->
//!   crate::Validate::Report::Report` and is registered in
//!   `Validate::Registry`.
//!
//! ## Limits
//!
//! - Declaration-only router; each leaf owns its checks and diagnostics.

pub mod Bundle_Dce;

pub mod Defines;

pub mod Derivations;

pub mod Dto_Contracts;

pub mod Fact_Derived_Keys;

pub mod Facts;

pub mod Golden;

pub mod Knowledge_Dce_Parity;

pub mod Oxc_Facade;

pub mod Profiles;

pub mod Provenance;

pub mod Runtime_Ts;

pub mod Shared_Framework;

pub mod Tauri_Config;
