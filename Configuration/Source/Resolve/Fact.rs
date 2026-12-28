//! # Resolve::Fact: the document a producer writes beside its output
//!
//! ## Contract
//!
//! - `Struct`: the document a producer writes beside its output: `Schema` and
//!   `Services`.
//!
//! ## Limits
//!
//! - A plain data shape; `Load::Fn` parses it.

/// The document a producer writes beside its output.
#[derive(Debug, Deserialize)]
pub struct Struct {

	/// The schema identifier the document declares.
	pub Schema:String,

	/// The services the producer derived; empty when absent.
	#[serde(default)]
	pub Services:Vec<Service::Struct>,
}

use serde::Deserialize;

use super::Service;
