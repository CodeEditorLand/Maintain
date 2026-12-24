//! # Test::Oracle::Refuse: Refuse cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ANameDeclaredTwiceIsRefused`, `ASourceThatDoesNotParseIsRefused`, `AnUnsupportedExtensionIsRefusedNotGuessed`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ANameDeclaredTwiceIsRefused;

pub mod ASourceThatDoesNotParseIsRefused;

pub mod AnUnsupportedExtensionIsRefusedNotGuessed;
