//! # Test::Knowledge::SampledExtractorContract::Command: Command cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Command_RegisterCommand_Sampled`,
//!   `Command_Synthetic_Registration_Rows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Command/Command_RegisterCommand_Sampled.rs"]
pub mod Command_RegisterCommand_Sampled;

#[path = "Command/Command_Synthetic_Registration_Rows.rs"]
pub mod Command_Synthetic_Registration_Rows;
