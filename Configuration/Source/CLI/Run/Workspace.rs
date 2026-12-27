//! # CLI::Run::Workspace: build, environment and policy handlers
//!
//! ## Contract
//!
//! - Declares the workspace handlers: `Build`, `Clean`, `Container`, `Debug`,
//!   `Dev`, `Legacy`, `List`, `Policy` and `Scopes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Build;

pub mod Clean;

pub mod Container;

pub mod Debug;

pub mod Dev;

pub mod Legacy;

pub mod List;

pub mod Policy;

pub mod Scopes;
