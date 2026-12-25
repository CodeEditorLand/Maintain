//! # Test::Codegen::TransportManifest::Coverage: Coverage cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Common_Ipc_Channels_Covered`,
//!   `Handlers_Covered`, `Manifest_Rows_Validate`, `Reverse_Routes_Covered`,
//!   `Sky_Events_Covered`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Coverage/Common_Ipc_Channels_Covered.rs"]
pub mod Common_Ipc_Channels_Covered;

#[path = "Coverage/Handlers_Covered.rs"]
pub mod Handlers_Covered;

#[path = "Coverage/Manifest_Rows_Validate.rs"]
pub mod Manifest_Rows_Validate;

#[path = "Coverage/Reverse_Routes_Covered.rs"]
pub mod Reverse_Routes_Covered;

#[path = "Coverage/Sky_Events_Covered.rs"]
pub mod Sky_Events_Covered;
