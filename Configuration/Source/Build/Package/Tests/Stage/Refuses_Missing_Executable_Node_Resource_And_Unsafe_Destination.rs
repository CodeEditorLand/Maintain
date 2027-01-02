//! # Build::Package::Tests::Stage::Refuses_Missing_Executable_Node_Resource_And_Unsafe_Destination: stage refuses a missing executable or node, a missing resource and an unsafe destination

/// Stage refuses a missing executable or node, a missing resource and an unsafe destination.
#[test]
fn Refuses_Missing_Executable_Node_Resource_And_Unsafe_Destination() {
	let Temp = Temp::New("stage-refuse");

	let (Source, Plan) = Tauri_Stage_Source(&Temp, "refuse");

	let mut Missing_Exe = Source.clone();

	Missing_Exe.Executable_Path = Some(
		Temp.Path.join("land/Target/debug/absent.exe").display().to_string(),
	);

	let Cause = Stage::Stage_Source(&Missing_Exe, &Plan).unwrap_err();

	assert!(Cause.contains("executable is missing"), "{Cause}");

	let mut Missing_Node = Source.clone();

	Missing_Node.Node.Source = Temp
		.Path
		.join("land/Element/SideCar/absent/node.exe")
		.display()
		.to_string();

	let Cause = Stage::Stage_Source(&Missing_Node, &Plan).unwrap_err();

	assert!(Cause.contains("node executable is missing"), "{Cause}");

	let mut Missing_Resource = Source.clone();

	Missing_Resource.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon",
		"../Missing/Resource":"Missing"
	});

	let Cause = Stage::Stage_Source(&Missing_Resource, &Plan).unwrap_err();

	assert!(Cause.contains("package resource source"), "{Cause}");

	let mut Escaping_Destination = Source.clone();

	Escaping_Destination.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"../escape.txt"
	});

	let Cause = Stage::Stage_Source(&Escaping_Destination, &Plan).unwrap_err();

	assert!(Cause.contains("not a safe relative path"), "{Cause}");

	assert!(
		!PathBuf::from(&Source.Package_Root)
			.parent()
			.expect("package parent")
			.join("escape.txt")
			.exists()
	);

	let mut Absolute_Destination = Source.clone();

	Absolute_Destination.Map = json!({
		"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"C:/escape.txt"
	});

	let Cause = Stage::Stage_Source(&Absolute_Destination, &Plan).unwrap_err();

	assert!(Cause.contains("not a safe relative path"), "{Cause}");

	let mut Wrong_App_Root = Source.clone();

	Wrong_App_Root.App_Root = Temp.Path.join("elsewhere").display().to_string();

	let Cause = Stage::Stage_Source(&Wrong_App_Root, &Plan).unwrap_err();

	assert!(Cause.contains("is not <packageRoot>/app"), "{Cause}");
}

use std::path::PathBuf;

use serde_json::json;

use crate::Build::Package::Stage;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Source::Tauri_Stage_Source::Fn as Tauri_Stage_Source;
