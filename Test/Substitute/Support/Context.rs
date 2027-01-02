//! # Test::Substitute::Support::Context: the fixture context handed to the handlers: node and browser/common consumers for `terminalService@vs/terminal.ts`

/// The fixture context handed to the handlers: node and browser/common
/// consumers for `terminalService@vs/terminal.ts`.
pub(crate) fn Fn() -> Substitute::Contract::Context::ContractContextRowType {
	let mut Consumers = BBTreeMap::new();

	Consumers.insert(String::from("node"), 2usize);

	Consumers.insert(String::from("browser/common"), 1usize);

	Substitute::Contract::Context::ContractContextRowType {
		Consumers,

		Dependents: 3,

		Environment: Vec::new(),

		Holes: 0,

		Knowledge: PathBuf::from("Knowledge.redb"),

		Module: String::from("vs/terminal.ts"),

		Rest: String::from("Rest"),

		Root: PathBuf::from("../.."),

		Service: String::from("terminalService@vs/terminal.ts"),

		Side: String::from("node"),

		Symbol: String::from("ITerminalService"),
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use LibraryMaintain::Build::Driver::Substitute;
