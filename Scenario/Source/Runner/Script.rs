//! # Scenario::Runner::Script: in-page expressions for the workbench-command action
//!
//! ## Contract
//!
//! - `SCM_Command::Fn(Command, Arguments, Path_Text) -> String`: the expression
//!   that resolves one SCM resource state from `__CEL_SERVICES__.SCM` and
//!   executes the real workbench command with that resource appended to the
//!   declared arguments.
//! - `Workbench_Command::Fn(Command, Arguments) -> String`: the expression that
//!   executes one workbench command through the workbench facade (the CDP
//!   fallback of `workbench-command`).
//!
//! ## Limits
//!
//! - Builds script text only; evaluates nothing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod SCM_Command;

pub mod Workbench_Command;
