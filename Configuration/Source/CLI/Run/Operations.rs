//! # CLI::Run::Operations: repository, release and process handlers
//!
//! ## Contract
//!
//! - Declares the operations handlers: `Integration`, `Repository`, `Release`,
//!   `Run`, `Script`, `Serve`, `Test`, `Transfer`, `Update` and `Watch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod Integration;

pub mod Repository;

pub mod Release;

pub mod Run;

pub mod Script;

pub mod Serve;

pub mod Test;

pub mod Transfer;

pub mod Update;

pub mod Watch;
