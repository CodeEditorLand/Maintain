//! # Oracle::Record::Parameter: one parameter of a declared callable
//!
//! ## Contract
//!
//! - `Struct`: one parameter of a declared callable.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// One parameter of a declared callable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {

	/// The parameter name, or its source text for a non-identifier pattern.
	pub Name:String,

	/// The declared type text, or `None` when unannotated.
	pub Type:Option<String>,

	/// Whether the parameter is marked optional.
	pub Optional:bool,

	/// Whether this is the rest parameter.
	pub Rest:bool,

	/// The default-value text, or `None` when absent.
	pub Default:Option<String>,
}

use serde::Serialize;
