//! # Build::Driver: the build transaction's procedures and entry points
//!
//! ## Contract
//!
//! - Declares the shared hook-fold procedure, the export, infer and substitute
//!   drivers, the derive/verify steps and the run and CLI entry points.
//! - `MUST` each child own its definition and invariant.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index.

pub mod Procedure;

pub mod Export;

pub mod Infer;

pub mod Substitute;

pub mod Derive;

pub mod Integrality;

pub mod Verify;

pub mod Run;

pub mod CLI;
