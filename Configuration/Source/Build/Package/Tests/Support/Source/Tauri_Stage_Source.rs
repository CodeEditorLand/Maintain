//! # Build::Package::Tests::Support::Source::Tauri_Stage_Source: a minimal Tauri package source fixture

/// A minimal Tauri package source rooted at `<Temp>/land` with one executable,
/// one node binary and two resource sources.
pub(crate) fn Fn(
	Temp: &Temp,

	Name: &str,
) -> (Package_Source, crate::Build::Resolution::Plan::ResolutionPlanRow::Struct) {
	let Land = Temp.Path.join("land");

	let Binary = format!("Mountain{}", std::env::consts::EXE_SUFFIX);

	Write_File(
		&Land,
		&format!("Target/debug/{Binary}"),
		b"mountain-executable-fixture",
	);

	let Triple = ::BuildTarget::Detect::Fn().expect("target triple");

	let Node = ::BuildTarget::Node::Executable::Fn(&Land, &Triple, "24");

	Write_File(
		&Land,
		&Node
			.strip_prefix(&Land)
			.expect("node under land")
			.display()
			.to_string(),
		b"node-executable-fixture",
	);

	Write_File(
		&Land,
		"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/index.js",
		b"module.exports = 'cocoon';\n",
	);

	Write_File(&Land, "Element/Sky/Target/Favicon/favicon.ico", b"icon");

	let Node_Name = Node
		.file_name()
		.expect("node file name")
		.to_string_lossy()
		.into_owned();

	let Package_Root = Temp
		.Path
		.join("built")
		.join(::Runtime::Host::Label::Fn())
		.join("Bundled")
		.join("Bundled")
		.join("debug-bundled");

	let Plan =
		crate::Build::Resolution::Plan::Fn::Fn(&Root(), "debug-bundled", &[])
			.expect("debug-bundled plan");

	(
		Package_Source {
			Land_Root: Land.display().to_string(),

			Build_Kind: String::from("product"),

			Source: String::from("Tauri"),

			Variant: String::from("Bundled"),

			Flavor: String::from("Bundled"),

			Profile: String::from("debug-bundled"),

			Target: String::from("debug"),

			Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

			Command: String::from(
				"Maintain Build --Profile debug-bundled -- --no-bundle",
			),

			Host: ::Runtime::Host::Label::Fn(),

			Package_Root: Package_Root.display().to_string(),

			App_Root: Package_Root.join("app").display().to_string(),

			Target_Dir: Land.join("Target/debug").display().to_string(),

			Map_Kind: String::from("tauriResources"),

			Map: json!({
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon":"Cocoon/Target/Bootstrap/Implementation/Cocoon",
				"../Sky/Target/Favicon":"Favicon"
			}),

			Destinations: vec![
				String::from("Cocoon/Target/Bootstrap/Implementation/Cocoon"),
				String::from("Favicon"),
			],

			Executable: Some(Executable_Facts {
				Name: Binary.clone(),

				Override: false,

				Source: None,
			}),

			Executable_Path: Some(
				Land.join("Target/debug").join(&Binary).display().to_string(),
			),

			Node: Node_Facts {
				Name: Node_Name,

				Source: Node.display().to_string(),

				Source_Version_Directory: Node
					.parent()
					.map(|Each| Each.display().to_string())
					.unwrap_or_default(),

				Version: String::from("v24.24.0"),
			},

			HTTP_Entrypoint: None,

			HTTP_Entrypoint_Present: false,

			Test: None,

			Notes: vec![String::from(Name)],
		},
		Plan,
	)
}

use serde_json::json;

use crate::Build::Package::Schema::{Executable_Facts, Node_Facts, Package_Source};
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
