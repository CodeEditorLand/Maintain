//! # DeriveEditor::Editor::Project::Model: the behavioural IR model records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Field`, `Operation`, `OperationKind`,
//!   `Parameter`, `RecordField`, `Service`, `Type`, `Variant`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Model/Field.rs"]
pub mod Field;

#[path = "Model/Operation.rs"]
pub mod Operation;

#[path = "Model/OperationKind.rs"]
pub mod OperationKind;

#[path = "Model/Parameter.rs"]
pub mod Parameter;

#[path = "Model/RecordField.rs"]
pub mod RecordField;

#[path = "Model/Service.rs"]
pub mod Service;

#[path = "Model/Type.rs"]
pub mod Type;

#[path = "Model/Variant.rs"]
pub mod Variant;
