//! # Test::Documentation::Documentation::Render::RenderItemCache: RenderItemCache

#[test]
fn Fn() {
	let Root_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-item-cache",
		"item",
	);

	let Root = Root_Path.as_path();

	let Directory = Root.join("Element/Alpha");

	fs::create_dir_all(Directory.join("Configuration/Source")).expect("source");

	fs::write(
		Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("manifest");

	fs::write(
		Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() {}\n",
	)
	.expect("library");

	fs::write(
		Directory.join("Configuration/Source/Module.rs"),
		"pub fn item() {}\n",
	)
	.expect("module");

	let Doc = Directory.join(Tree::Path).join("doc");

	fs::create_dir_all(Doc.join("LibraryAlpha/Module")).expect("item pages");

	fs::create_dir_all(Doc.join("src/LibraryAlpha")).expect("source pages");

	fs::write(Doc.join("LibraryAlpha/index.html"), "<p>root</p>")
		.expect("root page");

	fs::write(Doc.join("LibraryAlpha.json"), "{\"format_version\":1}")
		.expect("crate json");

	fs::write(Doc.join("LibraryAlpha/Module/fn.item.html"), "<p>item one</p>")
		.expect("item page");

	fs::write(Doc.join("src/LibraryAlpha/Module.rs.html"), "<p>source one</p>")
		.expect("source page");

	let Element = Scope::Struct { Name:"Alpha".to_string(), Directory };

	let Active = "1.0.0-nightly (test)";

	let Targets = Crate::Targets(&Element.Directory).expect("targets");

	let Library = Targets
		.iter()
		.find(|Each| Each.Kind == Crate::Kind::Lib)
		.expect("lib")
		.clone();

	let Crate_Digest = Crate::Digest(Root, &Element, &Library, Active, "")
		.expect("crate digest");

	let Pages = Item::Pages(&Element, &Library);

	assert_eq!(
		Pages,
		vec![
			"LibraryAlpha.json".to_string(),
			"LibraryAlpha/Module/fn.item.html".to_string(),
			"LibraryAlpha/index.html".to_string(),
			"src/LibraryAlpha/Module.rs.html".to_string(),
		]
	);

	let Module_Digest = Hosted::Digest::File::Fn(
		&Element.Directory.join("Configuration/Source/Module.rs"),
	)
	.expect("module digest");

	let Library_Digest = Hosted::Digest::File::Fn(
		&Element.Directory.join("Configuration/Source/Library.rs"),
	)
	.expect("library digest");

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"LibraryAlpha/Module/fn.item.html",
			&Crate_Digest,
		),
		Module_Digest
	);

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"src/LibraryAlpha/Module.rs.html",
			&Crate_Digest,
		),
		Module_Digest
	);

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"LibraryAlpha/index.html",
			&Crate_Digest,
		),
		Library_Digest
	);

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"LibraryAlpha/Missing/fn.none.html",
			&Crate_Digest,
		),
		Crate_Digest
	);

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"LibraryAlpha.json",
			&Crate_Digest
		),
		Crate_Digest
	);

	let Cold =
		Item::Sync(&Element, &Library, &Crate_Digest).expect("cold sync");

	assert_eq!(Cold, Item::Stats { Pages:4, Reused:0, Changed:4 });

	let Bytes =
		fs::read(Doc.join("LibraryAlpha/index.html")).expect("root bytes");

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	assert_eq!(
		Hosted::Stage::Cache::Read_Object(&Crate::Manager(&Element), &Digest),
		Some(Bytes)
	);

	let Warm =
		Item::Sync(&Element, &Library, &Crate_Digest).expect("warm sync");

	assert_eq!(Warm, Item::Stats { Pages:4, Reused:4, Changed:0 });

	fs::write(Doc.join("LibraryAlpha/Module/fn.item.html"), "<p>item two</p>")
		.expect("changed item page");

	let Changed_Page = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("changed page sync");

	assert_eq!(Changed_Page, Item::Stats { Pages:4, Reused:3, Changed:1 });

	fs::write(
		Element.Directory.join("Configuration/Source/Module.rs"),
		"pub fn item() -> u32 { 1 }\n",
	)
	.expect("changed module source");

	let Changed_Source = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("changed source sync");

	assert_eq!(Changed_Source, Item::Stats { Pages:4, Reused:2, Changed:2 });

	let _ = fs::remove_dir_all(Root);
}

use std::fs;

use LibraryMaintain::Documentation::{
	Render::{Crate, Item},
	Scope,
	Tree,
};
