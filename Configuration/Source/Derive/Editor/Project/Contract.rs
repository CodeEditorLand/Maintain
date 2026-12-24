//! # Derive::Editor::Project::Contract: the projection contract records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Diagnostic`, `Fingerprint`, `GeneratorIdentity`, `Module`, `Projection`, `Schema`, `SourceIdentity`, `Span`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Diagnostic;

pub mod Fingerprint;

pub mod GeneratorIdentity;

pub mod Module;

pub mod Projection;

pub mod Schema;

pub mod SourceIdentity;

pub mod Span;
