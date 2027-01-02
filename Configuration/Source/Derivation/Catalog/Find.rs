//! # Derivation::Catalog::Find: look up one catalog row by stable domain id
//!
//! ## Contract
//!
//! - `Fn(ID: &str) -> Option<Entry>`: finds the first `Catalog::All` row whose `ID` equals the given id.
//!
//! ## Limits
//!
//! - Lookup over `All::Fn`; no second table.

/// Look up one registered row by its stable domain id.
pub fn Fn(ID: &str) -> Option<super::Entry_Row::Struct> {
	super::All::Fn().into_iter().find(|Each| Each.ID == ID)
}
