//! # Inventory::Manifest::Support::Read: manifest field readers
//!
//! ## Contract
//!
//! - Declares `Carried`, `Document`, `Field`, `Found`, `Key`, `NPM` and
//!   `Workspace`: the readers that pull a manifest's own identity values.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its reader.

pub(in crate::Inventory::Manifest) mod Carried;

pub(in crate::Inventory::Manifest) mod Document;

pub(in crate::Inventory::Manifest) mod Field;

pub(in crate::Inventory::Manifest) mod Found;

pub(in crate::Inventory::Manifest) mod Key;

pub(in crate::Inventory::Manifest) mod NPM;

pub(in crate::Inventory::Manifest) mod Workspace;
