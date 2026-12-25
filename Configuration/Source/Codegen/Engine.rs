//! # Codegen::Engine: the shared dispatch, effect and template support
//!
//! ## Contract
//!
//! - `Schema index`: declares the shared codegen children `All`, `Contract`,
//!   `Emit`, `Reconcile`, `Run`, `Show`, `Table` and `Verb`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the generators share one dispatch list, one write effect and one
//! template validator, so the support lives in one category.
//!
//! Schema index: `Engine` declares the shared codegen support modules.

pub mod All;

pub mod Contract;

pub mod Emit;

pub mod Reconcile;

pub mod Run;

pub mod Show;

pub mod Table;

pub mod Verb;
