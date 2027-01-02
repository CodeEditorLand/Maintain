//! # Tools::TauriSurface::Command: the `generate_handler!` parsing, command indexing, wire-name resolution and feature filtering
//!
//! ## Contract
//!
//! - Schema index: declares the children `Features`, `Index`, `Parse`,
//!   `Resolve`, `Row`; holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the `generate_handler!` parsing, command indexing, wire-name
//! resolution and feature filtering.

pub mod Features;

pub mod Index;

pub mod Parse;

pub mod Resolve;

pub mod Row;
