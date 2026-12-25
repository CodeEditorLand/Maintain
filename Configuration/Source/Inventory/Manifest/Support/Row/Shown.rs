//! # Inventory::Manifest::Shown: The word the table prints for a value a manifest did not declare.
//!
//! ## Contract
//!
//! - `Fn`: The word the table prints for a value a manifest did not declare.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The word the table prints for a value a manifest did not declare.
pub fn Fn(Value:Option<&str>) -> &str { M!(Take_Some_Or(Value, Each, "-")) }

use toml_edit::{DocumentMut, Item, TableLike, Value};
