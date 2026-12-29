//! # Test::Boundary::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Emit_State`, `Land_Root`, `Temp_Root`,
//!   `Write_Element`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Emit_State.rs"]
pub mod Emit_State;

#[path = "Support/Land_Root.rs"]
pub mod Land_Root;

#[path = "Support/Temp_Root.rs"]
pub mod Temp_Root;

#[path = "Support/Write_Element.rs"]
pub mod Write_Element;
