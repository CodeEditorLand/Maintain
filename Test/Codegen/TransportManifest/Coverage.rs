//! # Test::Codegen::TransportManifest::Coverage: Coverage cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Common_Ipc_Channels_Covered`, `Handlers_Covered`, `Manifest_Rows_Validate`, `Reverse_Routes_Covered`, `Sky_Events_Covered`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Common_Ipc_Channels_Covered;

pub mod Handlers_Covered;

pub mod Manifest_Rows_Validate;

pub mod Reverse_Routes_Covered;

pub mod Sky_Events_Covered;
