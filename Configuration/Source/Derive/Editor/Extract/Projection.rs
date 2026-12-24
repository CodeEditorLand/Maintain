//! # Derive::Editor::Extract::Projection: the projection pass and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Attempt`, `ContainsThis`, `Extractor`, `Fn`, `Inferred`, `Mutated`, `Pending`, `PendingParameter`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Attempt;

pub mod ContainsThis;

pub mod Extractor;

pub mod Fn;

pub mod Inferred;

pub mod Mutated;

pub mod Pending;

pub mod PendingParameter;
