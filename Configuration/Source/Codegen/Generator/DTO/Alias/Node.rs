//! # Codegen::Generator::DTO::Alias::Node: one node of the Mountain alias module tree
//!
//! ## Contract
//!
//! - `Struct`: one node of the Mountain alias module tree: the `(alias name,
//!   Common path)` rows in this module and its child modules by name.

/// One node of the Mountain alias module tree.
#[derive(Default)]
pub struct Struct {

	/// `(alias name, Common path)` rows in this module.
	pub Aliases:BTreeMap<String, String>,

	/// Child modules by name.
	pub Children:BTreeMap<String, Struct>,
}

use std::collections::BTreeMap;
