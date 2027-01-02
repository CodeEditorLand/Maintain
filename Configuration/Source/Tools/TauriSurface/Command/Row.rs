//! # Tools::TauriSurface::Command::Row: registered command, handler entry and command definition rows
//!
//! ## Contract
//!
//! - Schema index: declares the children `CommandDefinition`, `HandlerEntry`,
//!   `RegisteredCommand`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: registered command, handler entry and command definition rows.

pub mod CommandDefinition;

pub mod HandlerEntry;

pub mod RegisteredCommand;
