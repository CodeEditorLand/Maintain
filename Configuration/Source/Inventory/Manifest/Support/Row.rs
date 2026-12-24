//! # Inventory::Manifest::Support::Row: manifest rows and display words
//!
//! ## Contract
//!
//! - Declares `Identity`, `Shown` and `Word`: the row one manifest contributes
//!   and the words the table prints for it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub(in crate::Inventory::Manifest) mod Identity;

pub(in crate::Inventory::Manifest) mod Shown;

pub(in crate::Inventory::Manifest) mod Word;
