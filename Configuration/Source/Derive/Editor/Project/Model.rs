//! # Derive::Editor::Project::Model: the behavioural IR model records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Field`, `Operation`, `OperationKind`, `Parameter`, `RecordField`, `Service`, `Type`, `Variant`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Field;

pub mod Operation;

pub mod OperationKind;

pub mod Parameter;

pub mod RecordField;

pub mod Service;

pub mod Type;

pub mod Variant;
