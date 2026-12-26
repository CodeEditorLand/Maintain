//! # Oracle::Record::Report: everything one module declares
//!
//! ## Contract
//!
//! - `Struct`: everything one module declares.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// Everything one module declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Struct {

	/// The report schema name.
	pub Schema:String,

	/// The source revision the report belongs to.
	pub Revision:String,

	/// What the report observed.
	pub Status:String,

	/// The module path as the source named it.
	pub Path:String,

	/// The language name (`typescript` or `javascript`).
	pub Language:String,

	/// SHA-256 of the whole module text.
	#[serde(rename = "SourceSha256")]
	pub SourceSHA256:String,

	/// The top-level declarations found.
	pub Declarations:Vec<Declaration>,

	/// The `createProxyIdentifier` bindings found.
	pub Proxies:Vec<Proxy>,

	/// The module imports found.
	pub Imports:Vec<Import>,

	/// The exported names found.
	pub Exports:Vec<String>,

	/// What could not be resolved, named rather than described.
	pub Unresolved:Vec<String>,

	/// Open obligations the report does not resolve.
	pub Demands:Vec<String>,
}

use serde::Serialize;

use crate::Oracle::{
	Record::Declaration::Struct as Declaration,
	Scan::{Import::Struct as Import, Proxy::Struct as Proxy},
};
