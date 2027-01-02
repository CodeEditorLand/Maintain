//! # Build::Package::Tests::Source::Source_Derives_Plan_Labels_And_Node_Facts: Source derives plan labels, node facts and the typed package source

/// Source derives plan labels, node facts and the typed package source.
#[test]
fn Source_Derives_Plan_Labels_And_Node_Facts() {
	let Temp = Temp::New("source");

	let Land = Temp.Path.join("land");

	std::fs::create_dir_all(&Land).expect("land root");

	let Real_Root = Root();

	let Context = crate::Build::Resolution::Plan::Resolve::Fn(
		&Real_Root,
		"debug-bundled",
		&[],
		&[],
		&Empty_Configuration(),
	)
	.expect("resolve debug-bundled");

	let Triple = ::BuildTarget::Detect::Fn().expect("target triple");

	let Node = ::BuildTarget::Node::Executable::Fn(&Land, &Triple, "24");

	if let Some(Parent) = Node.parent() {
		std::fs::create_dir_all(Parent).expect("node directory");
	}

	std::fs::write(&Node, b"node-fixture").expect("node executable");

	Write_File(
		&Land,
		"Element/SideCar/Cache.json",
		format!("{{\"Entries\":{{\"{Triple}/NODE/24\":\"v24.24.0\"}}}}")
			.as_bytes(),
	);

	let Request = Stage::Request {
		Requested: true,

		Package_Root: None,

		Built_Root: None,

		Exe_Path: None,
	};

	let Derived =
		Source::Derive(&Land, &Context.Plan, &Context.Environment, &Request)
			.expect("derive package source");

	let Segments: Vec<&str> = Context.Plan.Staging.split('/').collect();

	let Host = ::Runtime::Host::Label::Fn();

	let Package_Root =
		Land.join("built").join(&Host).join(&Context.Plan.Staging);

	assert_eq!(Derived.Variant, Segments[0]);

	assert_eq!(Derived.Flavor, Segments[1]);

	assert_eq!(Derived.Profile, "debug-bundled");

	assert_eq!(Derived.Source, "Tauri");

	assert_eq!(Derived.Target, "debug");

	assert_eq!(Derived.Host, Host);

	assert_eq!(Derived.Package_Root, Package_Root.display().to_string());

	assert_eq!(
		Derived.App_Root,
		Package_Root.join("app").display().to_string()
	);

	assert_eq!(
		Derived.Node.Name,
		Node.file_name().expect("node name").to_string_lossy().to_string()
	);

	assert_eq!(Derived.Node.Version, "v24.24.0");

	assert_eq!(Derived.Node.Source, Node.display().to_string());

	assert_eq!(Derived.Map_Kind, "tauriResources");

	assert!(Derived.Map.is_object());

	assert!(!Derived.Destinations.is_empty());

	let mut Sorted = Derived.Destinations.clone();

	Sorted.sort();

	Sorted.dedup();

	assert_eq!(Derived.Destinations, Sorted);

	assert_eq!(
		Derived.Executable.as_ref().expect("executable record").Name,
		format!("Mountain{}", std::env::consts::EXE_SUFFIX)
	);

	assert!(Derived.Executable_Path.is_some());
}

use crate::Build::Package::{Source, Stage};
use crate::Build::Package::Tests::Support::Scratch::Root::Fn as Root;
use crate::Build::Package::Tests::Support::Scratch::Temp::Struct as Temp;
use crate::Build::Package::Tests::Support::Scratch::Write_File::Fn as Write_File;
use crate::Build::Package::Tests::Support::Source::Empty_Configuration::Fn as Empty_Configuration;
