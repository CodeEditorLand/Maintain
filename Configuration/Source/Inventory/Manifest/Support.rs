//! # Inventory::Manifest::Support: private helpers for the manifest inventory
//!
//! ## Contract
//!
//! - Declares the private `Read` and `Row` categories that read manifest
//!   identity fields and build the printed rows.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Read;

pub(super) mod Row;
