//! # Oracle::Record::Declaration: one top-level declaration
//!
//! ## Contract
//!
//! - `Struct`: one top-level declaration.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

use serde::Serialize;

use crate::Oracle::Record::Evidence::Struct as Evidence;
use crate::Oracle::Record::Kind::Enum as Kind;
use crate::Oracle::Record::Member::Struct as Member;

/// One top-level declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// What kind of declaration it is.
	pub Kind:Kind,

	/// The declared name.
	pub Name:String,

	/// Direct heritage names, in declaration order.
	pub Heritage:Vec<String>,

	/// The aliased type text, for a type alias. `None` otherwise.
	pub Target:Option<String>,

	/// The members carried by the declaration.
	pub Members:Vec<Member>,

	/// The declaration's source span and digest.
	pub Evidence:Evidence,
}
