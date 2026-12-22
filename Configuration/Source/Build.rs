//! # Build: one Land build transaction
//!
//! ## Contract
//!
//! - Declares the modules of one build transaction: `Argument`, `Bundle`,
//!   `CLI`, `Decision`, `Derive`, `Edit`, `Environment`, `Error`, `Export`,
//!   `Infer`, `Procedure`, `Substitute`, `Fallback`, `Guard`, `Manifest`,
//!   `Process`, `Run`, `Target`, `Text`, `Variant` and `Verify`.
//! - `MUST` this module declare only those children; each child owns its
//!   definitions and invariants.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   build transaction.
//!
//! Schema index: `Build` declares the pieces of one build transaction.

pub mod Argument;

pub mod Bundle;

pub mod CLI;

pub mod Decision;

pub mod Derive;

pub mod Edit;

pub mod Environment;

pub mod Error;

pub mod Fact;

pub mod Export;

pub mod Host;

pub mod Infer;

/// One real build per store.
pub mod Lock;

/// The hook fold and settle pipeline every Build procedure shares.
pub mod Procedure;

pub mod Substitute;

pub mod Fallback;

pub mod Guard;

pub mod Manifest;

pub mod Process;

pub mod Route;

pub mod Run;

pub mod Target;

pub mod Text;

pub mod Variant;

/// The verification manifest the harness compares against.
pub mod Verify;

pub mod Mountain;
