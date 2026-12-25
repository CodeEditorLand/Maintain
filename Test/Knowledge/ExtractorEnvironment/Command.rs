//! # Test::Knowledge::ExtractorEnvironment::Command: Command cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Command_Keybinding_Registrars_Are_Not_Read`,
//!   `Command_Pinned_VSCodeTestData`, `Command_Pinned_WindowActions`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Command/Command_Keybinding_Registrars_Are_Not_Read.rs"]
pub mod Command_Keybinding_Registrars_Are_Not_Read;

#[path = "Command/Command_Pinned_VSCodeTestData.rs"]
pub mod Command_Pinned_VSCodeTestData;

#[path = "Command/Command_Pinned_WindowActions.rs"]
pub mod Command_Pinned_WindowActions;
