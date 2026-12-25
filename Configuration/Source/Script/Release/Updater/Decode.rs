//! # Script::Release::Updater::Decode: Decode leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Decode_Base64`, `Minisign_Key_ID`,
//!   `Verify_Signature`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Decode_Base64;

pub mod Minisign_Key_ID;

pub mod Verify_Signature;
