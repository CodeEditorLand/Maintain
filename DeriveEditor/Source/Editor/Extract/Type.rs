//! # DeriveEditor::Editor::Extract::Type: the type and decorator helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collapse`, `Decorator`, `Fingerprint`, `SpanOf`,
//!   `TypeName`, `TypeOf`, `Union_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Type/Collapse.rs"]
pub mod Collapse;

#[path = "Type/Decorator.rs"]
pub mod Decorator;

#[path = "Type/Fingerprint.rs"]
pub mod Fingerprint;

#[path = "Type/SpanOf.rs"]
pub mod SpanOf;

#[path = "Type/TypeName.rs"]
pub mod TypeName;

#[path = "Type/TypeOf.rs"]
pub mod TypeOf;

#[path = "Type/Union_.rs"]
pub mod Union_;
