//! # DeriveHandler::Handler::Extract::Read: the handler reader and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Join`, `ModuleOf`, `Normalise`, `Read`,
//!   `WireOf`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Read/Fn.rs"]
pub mod Fn;

#[path = "Read/Join.rs"]
pub mod Join;

#[path = "Read/ModuleOf.rs"]
pub mod ModuleOf;

#[path = "Read/Normalise.rs"]
pub mod Normalise;

#[path = "Read/Read.rs"]
pub mod Read;

#[path = "Read/WireOf.rs"]
pub mod WireOf;
