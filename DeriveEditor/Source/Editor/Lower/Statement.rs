//! # DeriveEditor::Editor::Lower::Statement: the statement lowering
//!
//! ## Contract
//!
//! - `Schema index`: declares `Assign`, `Block`, `Conditional`, `For_`, `One`,
//!   `Update_`, `Value_`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Statement/Assign.rs"]
pub mod Assign;

#[path = "Statement/Block.rs"]
pub mod Block;

#[path = "Statement/Conditional.rs"]
pub mod Conditional;

#[path = "Statement/For_.rs"]
pub mod For_;

#[path = "Statement/One.rs"]
pub mod One;

#[path = "Statement/Update_.rs"]
pub mod Update_;

#[path = "Statement/Value_.rs"]
pub mod Value_;
