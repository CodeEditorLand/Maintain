//! # Codegen::Generator::Services::Record::BagKey: one key of the `CelServicesProbe` bag
//!
//! ## Contract
//!
//! - `Struct`: one key of the `CelServicesProbe` bag: its name, exact
//!   TypeScript key text, the Rest fact row behind it and its upstream schema
//!   member name.

/// One key of the `CelServicesProbe` bag.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Struct {

	/// The key name as written in the interface.
	pub Name:String,

	/// The exact TypeScript key text, including its leading doc comment.
	pub TS:String,

	/// The Rest fact row behind the key, or null for a purely authored key.
	pub Fact:Option<FactRef>,

	/// The upstream schema member name, or null.
	pub FactMember:Option<String>,
}

use super::FactRef::Struct as FactRef;
