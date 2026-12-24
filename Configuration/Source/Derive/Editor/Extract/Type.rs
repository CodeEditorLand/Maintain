//! # Derive::Editor::Extract::Type: the type and decorator helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collapse`, `Decorator`, `Fingerprint`, `SpanOf`, `TypeName`, `TypeOf`, `Union_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Collapse;

pub mod Decorator;

pub mod Fingerprint;

pub mod SpanOf;

pub mod TypeName;

pub mod TypeOf;

pub mod Union_;
