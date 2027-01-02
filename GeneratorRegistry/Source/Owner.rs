//! # GeneratorRegistry::Owner: one owner row in the generator registry
//!
//! ## Contract
//!
//! - `Struct`: one owner row in the generator registry.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryOwner` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the crate root declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Owners;

pub mod Validate;

/// One owner row of the generation ledger.
#[derive(Clone, Copy)]
pub struct Struct {
	/// Owner name (`Maintain`, `Exchange`, `Common`).
	pub Name: &'static str,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root: &'static str,

	/// Capabilities the owner provides.
	pub Provides: &'static [&'static str],
}

// Canonical owner-row Container kind (`Body = Owner`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryOwner",
	Struct,
	Columns = ["Name", "Root", "Provides"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one owner row.
pub type Type = Carrier::Row<Kind>;
