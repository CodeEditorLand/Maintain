//! # Oracle::Record::Member: one member of a declaration
//!
//! ## Contract
//!
//! - `Struct`: one member of a declaration.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

use serde::Serialize;

use crate::Oracle::Record::Coverage::Enum as Coverage;
use crate::Oracle::Record::Evidence::Struct as Evidence;
use crate::Oracle::Record::MemberKind::Enum as MemberKind;
use crate::Oracle::Record::Parameter::Struct as Parameter;

/// One member of a declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {
	/// The member name.
	pub Name:String,

	/// What kind of member it is.
	pub Kind:MemberKind,

	/// The parameters, empty for a non-callable member.
	pub Parameters:Vec<Parameter>,

	/// The return type, the property type, or the enum initialiser text.
	pub Type:Option<String>,

	/// Whether the member is marked optional.
	pub Optional:bool,

	/// Whether the member is marked static.
	pub Static:bool,

	/// Whether the member is declared here or inherited.
	pub Coverage:Coverage,

	/// The member's source span and digest.
	pub Evidence:Evidence,
}
