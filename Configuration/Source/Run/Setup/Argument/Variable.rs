//! # Run::Setup::Argument::Variable: Variable leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `DependencyEnvironmentVariable`,
//!   `DirEnvironmentVariable`, `LevelEnvironmentVariable`,
//!   `LiveReloadPortEnvironmentVariable`, `NodeEnvironmentVariable`,
//!   `NodeVersionEnvironmentVariable`, `ProfileEnvironmentVariable`,
//!   `WorkbenchEnvironmentVariable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DependencyEnvironmentVariable;

pub mod DirEnvironmentVariable;

pub mod LevelEnvironmentVariable;

pub mod LiveReloadPortEnvironmentVariable;

pub mod NodeEnvironmentVariable;

pub mod NodeVersionEnvironmentVariable;

pub mod ProfileEnvironmentVariable;

pub mod WorkbenchEnvironmentVariable;
