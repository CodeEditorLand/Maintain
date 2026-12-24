//! # Run::Values::Environment: the run's environment
//!
//! ## Contract
//!
//! - `Debug::Fn`, `Filter::Fn`, `Format::Fn`, `HotReload::Fn`, `Resolve::Fn`,
//!   `Validate::Fn`, `Watch::Fn` and `Workbench::Fn` expose the environment
//!   merge and its queries.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! Schema index: `Environment` declares the run's environment surface.

pub mod Merge;

pub mod Render;

pub mod Switch;
