//! # Console::Support: private helpers for the live Console
//!
//! ## Contract
//!
//! - Declares the private Console helpers: `Claims`, `Help`, `List_Commands`,
//!   `List_Services`, `Machine`, `Rest_Reducer`, `State` and `Store_Path`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each helper owns its contract.

pub(super) mod Claims;

pub(super) mod Help;

pub(super) mod List_Commands;

pub(super) mod List_Services;

pub(super) mod Machine;

pub(super) mod Rest_Reducer;

pub(super) mod State;

pub(super) mod Store_Path;
