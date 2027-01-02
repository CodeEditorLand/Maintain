//! # Build::Package::Tests::Support::Source::Rest_Stage_Source: a minimal Rest package source fixture

/// A minimal Rest package source rooted at `<Temp>/land` with the Rest tree and
/// one node binary.
pub(crate) fn Fn(
	Temp: &Temp,

	Name: &str,
) -> (Package_Source, crate::Build::Resolution::Plan::ResolutionPlanRow::Struct) {
	let Land = Temp.Path.join("land");

	let Tree = Land.join("Element/Rest/Target/Microsoft/VSCode");

	Write_File(&Tree, "serve.js", b"serve();\n");

	Write_File(&Tree, "out/main.js", b"main();\n");

	Write_File(&Tree, "extensions/git/package.json", b"{\"name\":\"git\"}\n");

	Write_File(&Tree, "product.json", b"{\"nameShort\":\"Land\"}\n");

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

	let Node_Name = Node
		.file_name()
		.expect("node file name")
		.to_string_lossy()
		.into_owned();

	let Plan =
		crate::Build::Resolution::Plan::Fn::Fn(&Root(), "debug-server-node", &[])
			.expect("debug-server-node plan");

	let Segments: Vec<&str> = Plan.Staging.split('/').collect();

	let Package_Root = Temp
		.Path
		.join("built")
		.join(::Runtime::Host::Label::Fn())
		.join(&Plan.Staging);

	let Source = Package_Source {
		Land_Root: Land.display().to_string(),

		Build_Kind: String::from("product"),

		Source: String::from("Rest"),

		Variant: Segments[0].to_string(),

		Flavor: Segments[1].to_string(),

		Profile: Plan.Profile.clone(),

		Target: match Plan.Cargo_Profile.as_str() {
			"dev" => String::from("debug"),

			_ => String::from("release"),
		},

		Commit: String::from("0123456789abcdef0123456789abcdef01234567"),

		Command: Plan.Commands.first().cloned().unwrap_or_default(),

		Host: ::Runtime::Host::Label::Fn(),

		Package_Root: Package_Root.display().to_string(),

		App_Root: Package_Root.join("app").display().to_string(),

		Target_Dir: Tree.display().to_string(),

		Map_Kind: String::from("restTree"),

		Map: json!({}),

		Destinations: Vec::new(),

		Executable: None,

		Executable_Path: None,

		Node: Node_Facts {
			Name: Node_Name,

			Source: Node.display().to_string(),

			Source_Version_Directory: Node
				.parent()
				.map(|Each| Each.display().to_string())
				.unwrap_or_default(),

			Version: String::from("v24.24.0"),
		},

		HTTP_Entrypoint: Some(String::from("serve.js")),

		HTTP_Entrypoint_Present: false,

		Test: None,

		Notes: vec![String::from(Name)],
	};

	(Source, Plan)
}

use serde_json::json;

use crate::Build::Package::Schema::{Node_Facts, Package_Source};
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
