//! # GeneratorRegistry::Input::Input_Declaration: one registry input declaration
//!
//! ## Contract
//!
//! - `Struct`: one registry input declaration.
//! - `Kind` / `Type`: the canonical `GeneratorRegistryInputDeclaration` Container kind and row type.
//! - Sibling leaves hold the table, lookup, validation and Container helpers.
//!
//! ## Limits
//!
//! - Plain data rows; the barrel `Input` declares this module.
//!
//! Schema index: this file declares its children and owns `Struct`, `Kind` and
//! `Type`.

pub mod As_Container;

pub mod Validate;

/// One explicit validator or gate input declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Whether the value names a file, an owner or a digest selector.
	pub Kind: Input_Kind,

	/// File path/directory/glob, owner name or ledger selector.
	pub Value: &'static str,
}

// Canonical input-declaration Container kind (`Body = Input_Declaration`).
Carrier::Define_Container_Kind!(
	Kind,
	"GeneratorRegistryInputDeclaration",
	Struct,
	Columns = ["Kind", "Value"],
	Validate = self::Validate::Fn
);

/// Canonical Container row for one input declaration.
pub type Type = Carrier::Row<Kind>;

use super::Input_Kind::Enum as Input_Kind;
