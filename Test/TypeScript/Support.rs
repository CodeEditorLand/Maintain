//! # Test::TypeScript::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Echo`, `Row`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Echo.rs"]
pub mod Echo;

#[path = "Support/Row.rs"]
pub mod Row;
