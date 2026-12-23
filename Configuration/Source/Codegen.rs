//! # Codegen: the generators over the Land tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the codegen children `All`, `Contract`, `DTO`,
//!   `Eliminated`, `Emit`, `Identity`, `SwallowRules`, `Product`, `Reconcile`,
//!   `Run`, `Services`, `Show`, `Sync`, `Table`, `Tier`, `Transport`, `Reverse`
//!   and `Verb`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: `--DryRun` is honoured once in `Run`, and the compiler forces a
//! new generator to add an arm there instead of a second entry point.
//!
//! Schema index: `Codegen` declares the codegen context of the crate.

pub mod All;

pub mod Contract;

pub mod DTO;

pub mod Eliminated;

pub mod Emit;

pub mod Identity;

pub mod SwallowRules;

pub mod Product;

pub mod Reconcile;

pub mod Reverse;

pub mod Run;

pub mod Services;

pub mod Show;

pub mod Sync;

pub mod Table;

pub mod Tier;

pub mod Transport;

pub mod Verb;
