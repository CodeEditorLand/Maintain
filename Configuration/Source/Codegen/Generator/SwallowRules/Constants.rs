//! # Codegen::Generator::SwallowRules::Constants: the SwallowRules path, template and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `MountainTarget`, `Producer`, `Target` and
//!   `Skeleton`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the SwallowRules constants.

pub mod Producer;

pub mod Skeleton;

pub mod Target;

pub mod MountainTarget;
