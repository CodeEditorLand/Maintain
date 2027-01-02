//! # Test::Validate::Validator::Store: store and shape validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `factory_shape_definition_checks_authored_parity`,
//!   `shape_exhaustiveness_fails_closed_without_facts`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Store/factory_shape_definition_checks_authored_parity.rs"]
pub mod factory_shape_definition_checks_authored_parity;

#[path = "Store/shape_exhaustiveness_fails_closed_without_facts.rs"]
pub mod shape_exhaustiveness_fails_closed_without_facts;
