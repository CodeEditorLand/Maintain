//! # CodegenContract::Derivation: the codegen-owned derivation domains
//!
//! ## Contract
//!
//! - `Schema index`: declares `DTO`, the `Maintain.Codegen.DTO` domain over
//!   `Derive::DTO`, `Contract` and `Generator::Codegen::Output::Eliminated`;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DTO` owns its own contract.
//!
//! Schema index: `Derivation` declares the codegen-owned derivation domains.

pub mod DTO;
