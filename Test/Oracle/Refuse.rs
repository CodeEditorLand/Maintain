//! # Test::Oracle::Refuse: Refuse cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ANameDeclaredTwiceIsRefused`,
//!   `ASourceThatDoesNotParseIsRefused`,
//!   `AnUnsupportedExtensionIsRefusedNotGuessed`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Refuse/ANameDeclaredTwiceIsRefused.rs"]
pub mod ANameDeclaredTwiceIsRefused;

#[path = "Refuse/ASourceThatDoesNotParseIsRefused.rs"]
pub mod ASourceThatDoesNotParseIsRefused;

#[path = "Refuse/AnUnsupportedExtensionIsRefusedNotGuessed.rs"]
pub mod AnUnsupportedExtensionIsRefusedNotGuessed;
