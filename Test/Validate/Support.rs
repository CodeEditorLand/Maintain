//! # Test::Validate::Support: shared test helpers and fixtures
//!
//! ## Contract
//!
//! - `Schema index`: declares `Core`, `Fixture`, `Generator`, `Incremental`,
//!   `Selection`, `TOML`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Core.rs"]
pub mod Core;

#[path = "Support/Fixture.rs"]
pub mod Fixture;

#[path = "Support/Generator.rs"]
pub mod Generator;

#[path = "Support/Incremental.rs"]
pub mod Incremental;

#[path = "Support/Selection.rs"]
pub mod Selection;

#[path = "Support/TOML.rs"]
pub mod TOML;
