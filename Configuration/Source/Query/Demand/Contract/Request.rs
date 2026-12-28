//! # Query::Demand::Contract::Request: one Element's stored construction questions

/// One Element's stored construction questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The Require document version; only `1` is accepted.
	pub Version:u32,

	/// The Element that owns the stored questions.
	pub Element:String,

	/// Named demands, keyed by demand name.
	pub Query:BBTreeMap<String, Demand>,
}

use bbtree::unsync::BBTreeMap;

use serde::Deserialize;

use super::Demand::Struct as Demand;
