//! # Test::Knowledge::Channel::Handler::Handler_Unresolved_Refused: Derived dispatcher pins refuse ambiguous/no-wire arms and helper leaves are derived

/// Derived dispatcher pins refuse a module pinned to two different wires and a
/// dispatched module with no exact wire and no vocabulary match; an ARRT export
/// that is neither pinned nor resolvable is a derived helper leaf (no hand
/// skip list), and an explicit dispatcher pin resolves the module.
#[test]
fn Handler_Unresolved_Refused() {
	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Empty =
		HandlerExtract::Record::WireTable::Fn(std::path::Path::new(""), "");

	let Helper = HandlerExtract::Read::Join::Fn(
		"pub async fn Fn() {}\n",
		&format!("{Base}/NoSuchHelperModule.rs"),
		&Empty,
	)
	.expect("an unpinned/unresolvable ARRT export is a derived helper leaf");

	assert!(Helper.is_empty());

	let Dispatcher = "Compositional::Trigger! { Match: command.as_str(), Rows: { \"one:wire\" => SomeHandler().await, \"two:wire\" => SomeHandler().await, } }";

	let Modules = vec!["Some::Handler".to_string()];

	let Ambiguous = HandlerExtract::Record::Dispatch::Pins(
		Dispatcher,
		std::path::Path::new(""),
		&Modules,
		&|_| None,
	);

	assert!(
		Ambiguous.is_err(),
		"two wires for one module must fail generation"
	);

	let NoWire = "Compositional::Trigger! { Match: command.as_str(), Rows: { prefix if command.starts_with(\"x:\") => SomeHandler().await, } }";

	assert!(
		HandlerExtract::Record::Dispatch::Pins(
			NoWire,
			std::path::Path::new(""),
			&Modules,
			&|_| None,
		)
		.is_err(),
		"a dispatched module with no exact wire and no vocabulary match must fail generation"
	);

	let Pinned = HandlerExtract::Record::Dispatch::Pins(
		"Compositional::Trigger! { Match: command.as_str(), Rows: { \"utilities:localhostURL:get\" => LocalhostURLGet().await, } }",
		std::path::Path::new(""),
		&Modules,
		&|_| None,
	);

	assert!(Pinned.is_err(), "an unresolved alias is not a pin");

	let Wires =
		HandlerExtract::Record::WireTable::Fn(std::path::Path::new(""), "");

	let mut Pinned_Wires = Wires;

	Pinned_Wires.Pins.insert(
		"Utilities::LocalhostURL::Get".to_string(),
		"utilities:localhostURL:get".to_string(),
	);

	let Resolved = HandlerExtract::Read::Join::Fn(
		"pub async fn Fn() {}\n",
		&format!("{Base}/Utilities/LocalhostURL/Get.rs"),
		&Pinned_Wires,
	)
	.expect("a dispatcher pin resolves the module");

	assert_eq!(Resolved.len(), 1);

	assert_eq!(Resolved[0].WireName, "utilities:localhostURL:get");
}
