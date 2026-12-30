//! # Codegen::Generator::Services::Check: validate the manifest against the fact rows
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `Validate` gate and its private
//!   `Resolve`, `Evidence`, `SchemaFor` and `MemberExists` helpers; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Check` declares the Services validation helpers.

mod Evidence;

mod MemberExists;

mod Resolve;

mod SchemaFor;

pub mod Validate;
