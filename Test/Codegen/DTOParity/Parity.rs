//! # Test::Codegen::DTOParity::Parity: Parity cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ClassificationCounts`, `GateWiresDTOParity`,
//!   `MappedTargetsResolve`, `ParityPasses`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Parity/ClassificationCounts.rs"]
pub mod ClassificationCounts;

#[path = "Parity/GateWiresDTOParity.rs"]
pub mod GateWiresDTOParity;

#[path = "Parity/MappedTargetsResolve.rs"]
pub mod MappedTargetsResolve;

#[path = "Parity/ParityPasses.rs"]
pub mod ParityPasses;
