//! # CodegenEngine::Engine::Contract::Constants: the Contract generator constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Producer`, `Source` and `Consumers`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Contract constants.

pub mod Consumers;

pub mod Producer;

pub mod Source;
