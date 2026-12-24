//! # CLI::Run::Inspect::Parser: handlers that parse one input file
//!
//! ## Contract
//!
//! - Declares the parser handlers: `Activation`, `Assembly`, `Cell`, `Graph`,
//!   `Invocation`, `Manifest`, `Material` and `Provider`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Activation;

pub mod Assembly;

pub mod Cell;

pub mod Graph;

pub mod Invocation;

pub mod Manifest;

pub mod Material;

pub mod Provider;
