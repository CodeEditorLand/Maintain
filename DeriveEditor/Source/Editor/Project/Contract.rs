//! # DeriveEditor::Editor::Project::Contract: the projection contract records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Diagnostic`, `Fingerprint`, `GeneratorIdentity`,
//!   `Module`, `Projection`, `Schema`, `SourceIdentity`, `Span`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Diagnostic.rs"]
pub mod Diagnostic;

#[path = "Contract/Fingerprint.rs"]
pub mod Fingerprint;

#[path = "Contract/GeneratorIdentity.rs"]
pub mod GeneratorIdentity;

#[path = "Contract/Module.rs"]
pub mod Module;

#[path = "Contract/Projection.rs"]
pub mod Projection;

#[path = "Contract/Schema.rs"]
pub mod Schema;

#[path = "Contract/SourceIdentity.rs"]
pub mod SourceIdentity;

#[path = "Contract/Span.rs"]
pub mod Span;
