//! # Derive::Registration: service registrations as architectural facts
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the registration reader) and `Project`
//!   (the registration and receipt records).
//! - `MUST` read registrations without interpreting the implementation behind
//!   them (mechanism: `Extract` reads callee and argument names only).
//! - Refuses a behavioural description and a runtime claim: a registration
//!   states intent, not instantiation (mechanism: record types carry only
//!   registration facts).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//!
//! Schema index: `Registration` declares its child modules.

#[path = "Registration/Extract.rs"]
pub mod Extract;

#[path = "Registration/Project.rs"]
pub mod Project;
