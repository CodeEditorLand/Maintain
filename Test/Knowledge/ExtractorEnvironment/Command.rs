//! # Test::Knowledge::ExtractorEnvironment::Command: Command cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Command_Keybinding_Registrars_Are_Not_Read`, `Command_Pinned_VSCodeTestData`, `Command_Pinned_WindowActions`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Command_Keybinding_Registrars_Are_Not_Read;

pub mod Command_Pinned_VSCodeTestData;

pub mod Command_Pinned_WindowActions;
