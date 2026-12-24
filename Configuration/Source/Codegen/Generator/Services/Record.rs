//! # Codegen::Generator::Services::Record: the authored Services manifest row shapes
//!
//! ## Contract
//!
//! - `Schema index`: declares `FactRef`, `Member`, `BagKey`, `Derived`, `Row`
//!   and `Manifest`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Record` declares the Services manifest row types.

pub mod BagKey;

pub mod Derived;

pub mod FactRef;

pub mod Manifest;

pub mod Member;

pub mod Row;
