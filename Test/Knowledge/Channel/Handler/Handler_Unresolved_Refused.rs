//! # Test::Knowledge::Channel::Handler::Handler_Unresolved_Refused: Descriptor handler pins and target verifier negative controls

/// The canonical Descriptor handler targets yield module pins; every
/// HandlerSignature target resolves to exactly one extracted export, while a
/// missing or duplicated export fails; an ARRT export that is neither pinned
/// nor resolvable remains a derived helper leaf and an explicit pin resolves
/// the module.
#[test]
fn Handler_Unresolved_Refused() {
	let Base = "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

	let Empty = HandlerExtract::Record::WireTable::Fn(std::path::Path::new(""));

	let Helper = HandlerExtract::Read::Join::Fn(
		"pub async fn Fn() {}\n",
		&format!("{Base}/NoSuchHelperModule.rs"),
		&Empty,
	)
	.expect("an unpinned/unresolvable ARRT export is a derived helper leaf");

	assert!(Helper.is_empty());

	let Pins = HandlerExtract::Record::Dispatch::Pins()
		.expect("descriptor handler targets derive");

	assert_eq!(
		Pins.get(&String::from("Dispatch::Commands::Execute")).map(String::as_str),
		Some("commands:execute"),
		"Descriptor HandlerSignature pins the handler module to its wire"
	);

	assert!(HandlerExtract::Record::Dispatch::Verify_Targets(&[]).is_err());

	let Row = |Module: &str, FunctionName: &str, WireName: &str| {
		HandlerExtract::Project::Handler::ProjectHandlerRow {
			FunctionName: FunctionName.to_string(),
			WireName: WireName.to_string(),
			File: format!("Fixture/{Module}.rs"),
			Module: Module.to_string(),
		}
	};

	let mut Found = Vec::new();

	for (Wire, Target, _Asyncness, _Context, _Arguments) in
		Common::IPC::Descriptor::Table::Handler_Signatures()
	{
		let (Module, Export) = if Wire == "MountainIPCInvoke" {
			(Target.to_string(), String::from("Fn"))
		} else {
			let (Module, Export) = Target
				.rsplit_once("::")
				.expect("handler target has module/export");
			(Module.to_string(), Export.to_string())
		};

		Found.push(Row(&Module, &Export, Wire));
	}

	assert!(
		HandlerExtract::Record::Dispatch::Verify_Targets(&Found).is_ok(),
		"every Descriptor handler target resolves to one extracted export"
	);

	let Missing = {
		let mut Missing = Found.clone();
		Missing.pop();
		Missing
	};

	assert!(
		HandlerExtract::Record::Dispatch::Verify_Targets(&Missing).is_err(),
		"a Descriptor handler target with no extracted export must fail"
	);

	let Duplicate = {
		let mut Duplicate = Found.clone();
		Duplicate.push(Found[0].clone());
		Duplicate
	};

	assert!(
		HandlerExtract::Record::Dispatch::Verify_Targets(&Duplicate).is_err(),
		"a Descriptor handler target matching two exports must fail"
	);

	let Wrong_Wire = {
		let mut Wrong = Found.clone();
		Wrong[0].WireName = String::from("wrong:wire");
		Wrong
	};

	assert!(
		HandlerExtract::Record::Dispatch::Verify_Targets(&Wrong_Wire).is_err(),
		"a pinned export with the wrong wire must fail"
	);

	let mut Pinned_Wires =
		HandlerExtract::Record::WireTable::Derived(std::path::Path::new(""))
			.expect("descriptor pins derive");

	Pinned_Wires.Pins.insert(
		"Utilities::LocalhostURL::Get".to_string(),
		"utilities:localhostURL:get".to_string(),
	);

	let Resolved = HandlerExtract::Read::Join::Fn(
		"pub async fn Fn() {}\n",
		&format!("{Base}/Utilities/LocalhostURL/Get.rs"),
		&Pinned_Wires,
	)
	.expect("an explicit pin resolves the module");

	assert_eq!(Resolved.len(), 1);

	assert_eq!(Resolved[0].WireName, "utilities:localhostURL:get");
}

use ::DeriveHandler::Handler as HandlerExtract;
