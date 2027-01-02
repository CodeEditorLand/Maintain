//! # Test::Performance::Support: shared performance test fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Budget_Row`, `Temporary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Budget_Row.rs"]
pub mod Budget_Row;

#[path = "Support/Temporary.rs"]
pub mod Temporary;
