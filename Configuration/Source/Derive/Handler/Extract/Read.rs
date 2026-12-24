//! # Derive::Handler::Extract::Read: the handler reader and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Join`, `ModuleOf`, `Normalise`, `Read`, `WireOf`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fn;

pub mod Join;

pub mod ModuleOf;

pub mod Normalise;

pub mod Read;

pub mod WireOf;
