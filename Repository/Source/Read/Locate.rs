//! # Repository::Read::Locate: find and open the repository that owns a path
//!
//! ## Contract
//!
//! - `Schema index`: declares `Current` (the branch HEAD points at), `Handle`
//!   (the one open of a work tree), `Open` (find the owning repository) and
//!   `Scope` (the repositories one invocation covers).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Current;

pub mod Handle;

pub mod Open;

pub mod Scope;
