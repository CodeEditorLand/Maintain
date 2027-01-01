//! # Build::Driver::Substitute::Contract::Context: What one substitution hook is handed.

/// What one substitution hook is handed.
pub struct ContractContextRowType {

	/// The service row key (`ID@Module`).
	pub Service:String,

	/// The service symbol the referrers name.
	pub Symbol:String,

	/// The declaring module.
	pub Module:String,

	/// Where the service runs: node, browser, both or unknown.
	pub Side:String,

	/// How many modules reference the symbol.
	pub Dependents:usize,

	/// The boundary holes of the service.
	pub Holes:usize,

	/// Consumer counts by context (node, browser/common, ...).
	pub Consumers:BBTreeMap<String, usize>,

	/// The knowledge store path.
	pub Knowledge:PathBuf,

	/// The Land root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest:String,

	/// The profile environment pairs passed to child processes.
	pub Environment:Vec<(String, String)>,
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::{
	Substitute::{
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::ContractContextRowType as Context;
