//! # CLI::Run::Inspect::Report: handlers that summarise a tree or run gates
//!
//! ## Contract
//!
//! - Declares the report handlers: `Catalogue`, `Census`, `Declare`, `Gate` and
//!   `Parse`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Catalogue;

pub mod Census;

pub mod Declare;

pub mod Gate;

pub mod Parse;

pub mod ServiceGraph;
