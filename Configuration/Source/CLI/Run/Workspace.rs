//! # CLI::Run::Workspace: build, environment and policy handlers
//!
//! ## Contract
//!
//! - Declares the workspace handlers: `Build`, `Clean`, `Debug`, `Dev`,
//!   `Legacy`, `List`, `Policy`, `Scopes` and `TelemetryStack`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Build;

pub mod Clean;

pub mod Debug;

pub mod Dev;

pub mod Legacy;

pub mod List;

pub mod Policy;

pub mod Scopes;

pub mod TelemetryStack;
