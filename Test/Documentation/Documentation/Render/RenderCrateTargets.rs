//! # Test::Documentation::Documentation::Render::RenderCrateTargets: RenderCrateTargets

#[test]
fn RenderCrateTargets() {
	let At = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-targets",
		"parse",
	);

	let Explicit = At.join("Element/Explicit");

	fs::create_dir_all(Explicit.join("Configuration/Source/Bin"))
		.expect("source");

	fs::write(
		Explicit.join("Cargo.toml"),
		"[package]\nname = \"Explicit\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryExplicit\"\npath = \"Configuration/Source/Library.rs\"\n\n[[bin]]\nname = \"Explicit\"\npath = \"Configuration/Source/Main.rs\"\n\n[[bin]]\nname = \"Helper\"\npath = \"Configuration/Source/Bin/Helper.rs\"\n",
	)
	.expect("manifest");

	fs::write(
		Explicit.join("Configuration/Source/Library.rs"),
		"pub fn explicit() {}\n",
	)
	.expect("lib");

	fs::write(Explicit.join("Configuration/Source/Main.rs"), "fn main() {}\n")
		.expect("bin");

	fs::write(
		Explicit.join("Configuration/Source/Bin/Helper.rs"),
		"fn main() {}\n",
	)
	.expect("helper");

	let Targets = Crate::Targets(&Explicit).expect("targets");

	let Names: Vec<(&str, Crate::Kind, &str)> = Targets
		.iter()
		.map(|Each| (Each.Name.as_str(), Each.Kind, Each.Root.as_str()))
		.collect();

	assert_eq!(
		Names,
		vec![
			("Explicit", Crate::Kind::Bin, "Configuration/Source/Main.rs"),
			("Helper", Crate::Kind::Bin, "Configuration/Source/Bin/Helper.rs"),
			(
				"LibraryExplicit",
				Crate::Kind::Lib,
				"Configuration/Source/Library.rs",
			),
		]
	);

	let Lib =
		Targets.iter().find(|Each| Each.Kind == Crate::Kind::Lib).expect("lib");

	assert_eq!(Lib.Flags(), vec!["--lib".to_string()]);

	assert_eq!(Lib.Source_Root(), "Configuration/Source");

	let Bin = Targets.iter().find(|Each| Each.Name == "Helper").expect("bin");

	assert_eq!(Bin.Flags(), vec!["--bin".to_string(), "Helper".to_string()]);

	assert_eq!(Bin.Source_Root(), "Configuration/Source/Bin");

	// Default discovery when no explicit targets are declared.
	let Default = At.join("Element/Default");

	fs::create_dir_all(Default.join("src/bin/Tool")).expect("default source");

	fs::write(
		Default.join("Cargo.toml"),
		"[package]\nname = \"My-Package\"\nversion = \"0.1.0\"\n",
	)
	.expect("default manifest");

	fs::write(Default.join("src/lib.rs"), "pub fn library() {}\n")
		.expect("default lib");

	fs::write(Default.join("src/main.rs"), "fn main() {}\n")
		.expect("default main");

	fs::write(Default.join("src/bin/Extra.rs"), "fn main() {}\n")
		.expect("default extra");

	fs::write(Default.join("src/bin/Tool/main.rs"), "fn main() {}\n")
		.expect("default tool");

	let Discovered = Crate::Targets(&Default).expect("discovered targets");

	let Names: Vec<(&str, Crate::Kind)> =
		Discovered.iter().map(|Each| (Each.Name.as_str(), Each.Kind)).collect();

	assert_eq!(
		Names,
		vec![
			("Extra", Crate::Kind::Bin),
			("My-Package", Crate::Kind::Bin),
			("My_Package", Crate::Kind::Lib),
			("Tool", Crate::Kind::Bin),
		]
	);

	// Semantic digest tracks crate sources, rustdoc version and the library a
	// binary folds in; unrelated files do not move it.
	let Root_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-digest",
		"digest",
	);

	let Root = Root_Path.as_path();

	let Directory = Root.join("Element/Alpha");

	fs::create_dir_all(Directory.join("Configuration/Source")).expect("source");

	fs::write(
		Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n\n[[bin]]\nname = \"Alpha\"\npath = \"Configuration/Source/Main.rs\"\n",
	)
	.expect("manifest");

	fs::write(
		Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() {}\n",
	)
	.expect("lib");

	fs::write(Directory.join("Configuration/Source/Main.rs"), "fn main() {}\n")
		.expect("bin");

	let Element = Scope::Struct { Name: "Alpha".to_string(), Directory };

	let Active = "1.0.0-nightly (test)";

	let Targets = Crate::Targets(&Element.Directory).expect("targets");

	let Library = Targets
		.iter()
		.find(|Each| Each.Kind == Crate::Kind::Lib)
		.expect("lib")
		.clone();

	let Binary = Targets
		.iter()
		.find(|Each| Each.Kind == Crate::Kind::Bin)
		.expect("bin")
		.clone();

	let Library_Digest = Crate::Digest(Root, &Element, &Library, Active, "")
		.expect("lib digest");

	let Binary_Digest =
		Crate::Digest(Root, &Element, &Binary, Active, &Library_Digest)
			.expect("bin digest");

	assert_eq!(
		Library_Digest,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("stable lib digest")
	);

	assert_ne!(Library_Digest, Binary_Digest);

	assert_ne!(
		Binary_Digest,
		Crate::Digest(Root, &Element, &Binary, Active, "other-library")
			.expect("library-folded digest")
	);

	fs::write(Element.Directory.join("README.md"), "changed readme\n")
		.expect("readme");

	assert_eq!(
		Library_Digest,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("readme ignored")
	);

	fs::write(
		Element.Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() -> u32 { 1 }\n",
	)
	.expect("changed lib");

	let Changed_Library = Crate::Digest(Root, &Element, &Library, Active, "")
		.expect("changed lib digest");

	assert_ne!(Library_Digest, Changed_Library);

	let Changed_Binary =
		Crate::Digest(Root, &Element, &Binary, Active, &Changed_Library)
			.expect("changed bin digest");

	assert_ne!(Binary_Digest, Changed_Binary);

	assert_ne!(
		Changed_Library,
		Crate::Digest(Root, &Element, &Library, "2.0.0-nightly (next)", "")
			.expect("rustdoc digest")
	);

	fs::write(Root.join("Cargo.lock"), "version = 3\n").expect("lockfile");

	let Locked_Library = Crate::Digest(Root, &Element, &Library, Active, "")
		.expect("locked lib digest");

	assert_ne!(Changed_Library, Locked_Library);

	fs::remove_file(Root.join("Cargo.lock")).expect("remove lockfile");

	assert_eq!(
		Changed_Library,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("restored lockfile digest")
	);

	fs::write(
		Root.join("rust-toolchain.toml"),
		"[toolchain]\nchannel = \"nightly\"\n",
	)
	.expect("toolchain");

	let Toolchain_Library = Crate::Digest(Root, &Element, &Library, Active, "")
		.expect("toolchain lib digest");

	assert_ne!(Changed_Library, Toolchain_Library);

	fs::remove_file(Root.join("rust-toolchain.toml"))
		.expect("remove toolchain");

	assert_eq!(
		Changed_Library,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("restored toolchain digest")
	);

	let Manifest = Element.Directory.join("Cargo.toml");

	let Original_Manifest =
		fs::read_to_string(&Manifest).expect("manifest text");

	fs::write(
		&Manifest,
		format!("{Original_Manifest}\n# cache identity comment\n"),
	)
	.expect("manifest comment");

	assert_ne!(
		Changed_Library,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("manifest-changed lib digest")
	);

	fs::write(&Manifest, Original_Manifest).expect("restore manifest");

	assert_eq!(
		Changed_Library,
		Crate::Digest(Root, &Element, &Library, Active, "")
			.expect("restored manifest digest")
	);

	let _ = fs::remove_dir_all(&At);

	let _ = fs::remove_dir_all(Root);
}

use std::fs;

use ::DocumentationCore::Scope;
use LibraryMaintain::Documentation::Render::Crate;
