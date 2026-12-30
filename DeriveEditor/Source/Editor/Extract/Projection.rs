//! # DeriveEditor::Editor::Extract::Projection: the projection pass and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Attempt`, `ContainsThis`, `Extractor`, `Fn`,
//!   `Inferred`, `Mutated`, `Pending`, `PendingParameter`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Projection/Attempt.rs"]
pub mod Attempt;

#[path = "Projection/ContainsThis.rs"]
pub mod ContainsThis;

#[path = "Projection/Extractor.rs"]
pub mod Extractor;

#[path = "Projection/Fn.rs"]
pub mod Fn;

#[path = "Projection/Inferred.rs"]
pub mod Inferred;

#[path = "Projection/Mutated.rs"]
pub mod Mutated;

#[path = "Projection/Pending.rs"]
pub mod Pending;

#[path = "Projection/PendingParameter.rs"]
pub mod PendingParameter;
