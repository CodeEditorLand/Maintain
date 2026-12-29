//! # Codegen::Generator::Reverse::Constants: the Reverse generator path, template and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `AdaptersTarget`, `PolicyTarget`, `Producer`,
//!   `ProtocolTarget` and `Target`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Reverse constants.

pub mod AdaptersTarget;

pub mod PolicyTarget;

pub mod Producer;

pub mod ProtocolTarget;

pub mod Target;
