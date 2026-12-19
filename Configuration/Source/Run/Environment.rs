//! # Run::Environment: the run's environment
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

pub mod Debug;

pub mod Filter;

pub mod Format;

pub mod HotReload;

pub mod Resolve;

pub mod Validate;

pub mod Watch;

pub mod Workbench;
