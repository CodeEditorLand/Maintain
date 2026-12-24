//! # CLI::Run::Generate: generators, formatters and documentation handlers
//!
//! ## Contract
//!
//! - Declares the generate handlers: `Codegen`, `Derive`, `Documentation`,
//!   `Eliminate`, `Format`, `Implementation`, `Substitute`, `Template` and
//!   `TypeCheck`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Codegen;

pub mod Derive;

pub mod Documentation;

pub mod Eliminate;

pub mod Format;

pub mod Icon;

pub mod Implementation;

pub mod Substitute;

pub mod Template;

pub mod TypeCheck;
