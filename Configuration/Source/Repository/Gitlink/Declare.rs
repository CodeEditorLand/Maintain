//! # Repository::Gitlink::Declare: what a repository declares as a submodule
//!
//! ## Contract
//!
//! - `Schema index`: declares `Module` (one canonical `.gitmodules`
//!   spelling), `Submodule` (one declared submodule) and `Submodules` (every
//!   submodule one repository declares).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Module;

pub mod Submodule;

pub mod Submodules;
