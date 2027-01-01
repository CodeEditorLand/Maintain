//! # Test::Export::Support::Context: The fixture context the handlers digest.

/// The fixture context the handlers digest.
pub(crate) fn Fn() -> Context {
	Context {
		BuildArgs: Vec::new(),

		Config: LibraryMaintain::Configuration::MaintainConfigurationRow {
			Binary: None,

			BuildCommands: None,

			CLI: None,

			EnvironmentPrefixes: None,

			EnvironmentVariables: None,

			Features: None,

			Profiles: BBTreeMap::new(),

			Templates: None,

			Version: String::from("1"),

			Workbench: None,
		},

		Constraint: Store::Contract::Constraint::Type {
			Forbidden: Vec::new(),

			Host: String::from("Desktop"),

			ID: String::from("Active"),

			Required: vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],
		},

		Environment: BBTreeMap::new(),

		Knowledge: PathBuf::from("Knowledge.redb"),

		Profile: String::from("debug-mountain"),

		Package: LibraryMaintain::Build::Package::Stage::Request::Off(),

		Plan: None,

		Rest: String::from("Rest"),

		Root: PathBuf::from("."),

		Selection: Store::Contract::Selection::Type {
			Composition: String::from("Desktop+Sky"),

			Host: String::from("Desktop"),

			ID: String::from("Active"),
		},
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use LibraryMaintain::Build::Driver::Export::Contract::Context::ContractContextRowType as Context;
