//! # Test::StageCache::Manual::ManualRunIsIncrementalPerPageAndEquivalent: Manual::Run per-page incremental output matches a fresh cold tree.

/// Manual::Run per-page incremental output matches a fresh cold tree.
#[test]
fn ManualRunIsIncrementalPerPageAndEquivalent() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("manual-incremental");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let Readme = Root.join("Documentation/Manual/README.md");

	let Page_Changed = Root.join("Documentation/Manual/Profiles/debug.md");

	let Page_Stable =
		Root.join("Documentation/Manual/Profiles/debug-mountain.md");

	let Json_Page = Root.join("Documentation/Manual/index.json");

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("cold manual"),
		true
	);

	let Stable_Bytes = std::fs::read(&Page_Stable).expect("stable page");

	let Changed_Bytes = std::fs::read(&Page_Changed).expect("changed page");

	let Readme_Bytes = std::fs::read(&Readme).expect("readme");

	let Json_Bytes = std::fs::read(&Json_Page).expect("json page");

	let Stable_Modified = Modified(&Page_Stable);

	let (Stable_Identity, Stable_Marker) = Marker_For::Fn(
		Root,
		"maintain-manual",
		"page/Documentation/Manual/Profiles/debug-mountain.md",
	)
	.expect("stable page marker");

	assert_eq!(Stable_Marker.Outputs.len(), 1);

	assert_eq!(
		Stable_Marker.Outputs[0].At,
		"Documentation/Manual/Profiles/debug-mountain.md"
	);

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("warm manual"),
		false
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),
		Cache_Status::Hit,
		Why_Rebuilt::Current,
		false,
	);

	assert_eq!(Modified(&Page_Stable), Stable_Modified);

	let Pairings = Root.join(".config/land/profiles.toml");

	let Text = std::fs::read_to_string(&Pairings).expect("read pairings");

	let Mutated = Text.replacen(
		"[pair.debug]\ncargo_profile = \"dev\"",
		"[pair.debug]\ncargo_profile = \"release\"",
		1,
	);

	assert_ne!(Mutated, Text, "pairings fixture changed");

	std::fs::write(&Pairings, &Mutated).expect("write changed pairings");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("input-changed manual"),
		true
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		true,
	);

	assert_ne!(
		std::fs::read(&Page_Changed).expect("changed page"),
		Changed_Bytes
	);

	assert_ne!(std::fs::read(&Readme).expect("readme"), Readme_Bytes);

	assert_ne!(std::fs::read(&Json_Page).expect("json page"), Json_Bytes);

	assert_eq!(std::fs::read(&Page_Stable).expect("stable page"), Stable_Bytes);

	assert_eq!(Modified(&Page_Stable), Stable_Modified);

	let (Stable_Identity_After, _) = Marker_For::Fn(
		Root,
		"maintain-manual",
		"page/Documentation/Manual/Profiles/debug-mountain.md",
	)
	.expect("stable page marker after input change");

	assert_eq!(
		Stable_Identity_After.Input_Digest,
		Stable_Identity.Input_Digest
	);

	let Changed_After_Input = Modified(&Page_Changed);

	Evict_Marker(Root, "maintain-manual", "render");

	std::fs::remove_file(&Page_Stable).expect("remove stable page");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("deleted-page manual"),
		true
	);

	assert_eq!(
		std::fs::read(&Page_Stable).expect("restored page"),
		Stable_Bytes
	);

	assert_eq!(Modified(&Page_Changed), Changed_After_Input);

	let Template = Root.join(
		"Element/Maintain/Manual/Source/Text/Profiles/debug-mountain.md.template",
	);

	let Template_Text =
		std::fs::read_to_string(&Template).expect("read template");

	std::fs::write(
		&Template,
		format!("{Template_Text}\n\nIncremental template marker.\n"),
	)
	.expect("write template");

	Capture::Clear::Fn();

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(Root, false, false)
			.expect("template-changed manual"),
		true
	);

	Assert_Stage(
		&Capture::Last::Fn("Maintain.Manual"),
		Cache_Status::Miss,
		Why_Rebuilt::Input_Changed,
		true,
	);

	assert!(
		std::fs::read_to_string(&Page_Stable)
			.expect("template page")
			.contains("Incremental template marker.")
	);

	assert_eq!(Modified(&Page_Changed), Changed_After_Input);

	let Fresh = Scratch_Temp("manual-incremental-fresh");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, true);

	Prepare_Manual_Root(&Fresh.Root);

	Copy_File(&Pairings, &Fresh.Root.join(".config/land/profiles.toml"));

	Copy_File(
		&Template,
		&Fresh.Root.join(
			"Element/Maintain/Manual/Source/Text/Profiles/debug-mountain.md.template",
		),
	);

	assert_eq!(
		LibraryMaintain::Manual::Run::Fn(&Fresh.Root, false, false)
			.expect("fresh cold manual"),
		true
	);

	let Left =
		Hosted::Digest::Tree::Directory(&Root.join("Documentation/Manual"))
			.expect("incremental manual tree")
			.0;

	let Right = Hosted::Digest::Tree::Directory(
		&Fresh.Root.join("Documentation/Manual"),
	)
	.expect("fresh manual tree")
	.0;

	assert_eq!(Left, Right, "incremental manual equals cold manual");
}

use Hosted::Stage::{Cache_Status, Why_Rebuilt};

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Capture,
		Marker_For,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Common::Assert_Stage::Fn as Assert_Stage;
use crate::Support::Manual::Copy_File::Fn as Copy_File;
use crate::Support::Manual::Prepare_Manual_Root::Fn as Prepare_Manual_Root;
use crate::Support::Manual::Evict_Marker::Fn as Evict_Marker;
