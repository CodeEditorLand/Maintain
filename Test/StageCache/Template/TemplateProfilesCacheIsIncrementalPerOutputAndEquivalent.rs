//! # Test::StageCache::Template::TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent: Template::Profiles::Project caches per output and matches a fresh cold tree.

/// Template::Profiles::Project caches per output and matches a fresh cold tree.
#[test]
fn TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent() {
	let _Serial = Serial::Fn();

	let _Capture = Capture::Guard::Install();

	let Temp = Scratch_Temp("template-profiles");

	let Root = &Temp.Root;

	let _Environment = Environment::Cache::Fn(Root, true);

	Prepare_Manual_Root(Root);

	let Dir = Root.join(".config/land/generated/profiles");

	let Debug_Path = Dir.join("debug.toml");

	let Stable_Path = Dir.join("debug-mountain.toml");

	let Pairings_Path = Root.join(".config/land/generated/pairings.toml");

	let Aliases_Path = Root.join(".config/land/generated/aliases.toml");

	let Descriptors_Path =
		Root.join(".config/land/generated/Profile_Descriptors.rs");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("cold profiles"),
		true
	);

	assert!(Debug_Path.is_file());

	assert!(Stable_Path.is_file());

	assert!(Pairings_Path.is_file());

	assert!(Aliases_Path.is_file());

	assert!(Descriptors_Path.is_file());

	let Debug_Bytes = std::fs::read(&Debug_Path).expect("debug profile");

	let Stable_Bytes = std::fs::read(&Stable_Path).expect("stable profile");

	let Pairings_Bytes = std::fs::read(&Pairings_Path).expect("pairings");

	let Stable_Modified = Modified(&Stable_Path);

	assert!(
		Marker_For::Fn(Root, "maintain-template", "profile/debug").is_some()
	);

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("warm profiles"),
		false
	);

	assert_eq!(Modified(&Stable_Path), Stable_Modified);

	let Pairings = Root.join(".config/land/profiles.toml");

	let Text = std::fs::read_to_string(&Pairings).expect("read pairings");

	let Mutated = Text.replacen(
		"[pair.debug]\ncargo_profile = \"dev\"",
		"[pair.debug]\ncargo_profile = \"release\"",
		1,
	);

	assert_ne!(Mutated, Text, "pairings fixture changed");

	std::fs::write(&Pairings, &Mutated).expect("write changed pairings");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("input-changed profiles"),
		true
	);

	assert_ne!(std::fs::read(&Debug_Path).expect("debug profile"), Debug_Bytes);

	assert_eq!(
		std::fs::read(&Stable_Path).expect("stable profile"),
		Stable_Bytes
	);

	assert_eq!(Modified(&Stable_Path), Stable_Modified);

	assert_ne!(
		std::fs::read(&Pairings_Path).expect("pairings"),
		Pairings_Bytes
	);

	let Debug_Modified_After = Modified(&Debug_Path);

	std::fs::remove_file(&Stable_Path).expect("remove stable profile");

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(Root, false)
			.expect("deleted-output profiles"),
		true
	);

	assert_eq!(
		std::fs::read(&Stable_Path).expect("restored profile"),
		Stable_Bytes
	);

	assert_eq!(Modified(&Debug_Path), Debug_Modified_After);

	let Fresh = Scratch_Temp("template-profiles-fresh");

	let _Fresh_Environment = Environment::Cache::Fn(&Fresh.Root, true);

	Prepare_Manual_Root(&Fresh.Root);

	Copy_File(&Pairings, &Fresh.Root.join(".config/land/profiles.toml"));

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(&Fresh.Root, false)
			.expect("fresh cold profiles"),
		true
	);

	let Left = Hosted::Digest::Tree::Directory(&Root.join(
		Common::Profile::Layout::Build::GeneratedDirectory::Const,
	))
	.expect("incremental profile tree")
	.0;

	let Right = Hosted::Digest::Tree::Directory(&Fresh.Root.join(
		Common::Profile::Layout::Build::GeneratedDirectory::Const,
	))
	.expect("fresh profile tree")
	.0;

	assert_eq!(Left, Right, "incremental profiles equal cold profiles");

	let Disabled = Scratch_Temp("template-profiles-disabled");

	let _Disabled_Environment = Environment::Cache::Fn(&Disabled.Root, false);

	Prepare_Manual_Root(&Disabled.Root);

	assert_eq!(
		LibraryMaintain::Template::Profiles::Project::Fn(&Disabled.Root, false)
			.expect("disabled profiles"),
		true
	);

	assert_eq!(
		Marker_Count::Fn(&Disabled.Root, "maintain-template", "profile/debug"),
		0
	);
}

use TestSupport::{
	Environment,
	Serial,
	Stage::{
		Capture,
		Marker_Count,
		Marker_For,
	},
};

use crate::Support::Common::Scratch_Temp::Fn as Scratch_Temp;
use crate::Support::Common::Modified::Fn as Modified;
use crate::Support::Manual::Copy_File::Fn as Copy_File;
use crate::Support::Manual::Prepare_Manual_Root::Fn as Prepare_Manual_Root;
