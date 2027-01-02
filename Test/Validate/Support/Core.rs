//! # Test::Validate::Support::Core: repository root, options and file-read helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Default_Options`, `Read`, `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Core/Default_Options.rs"]
pub mod Default_Options;

#[path = "Core/Read.rs"]
pub mod Read;

#[path = "Core/Root.rs"]
pub mod Root;
