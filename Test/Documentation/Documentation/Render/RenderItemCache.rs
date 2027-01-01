//! # Test::Documentation::Documentation::Render::RenderItemCache: RenderItemCache

#[test]
fn RenderItemCache() {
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

	let Element = Scope::Struct { Name: "Alpha".to_string(), Directory };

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

	assert_eq!(Cold, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Bytes =
		fs::read(Doc.join("LibraryAlpha/index.html")).expect("root bytes");

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	assert_eq!(
		Hosted::Stage::Cache::Read_Object(&Crate::Manager(&Element), &Digest),
		Some(Bytes)
	);

	assert!(Crate::Record(
		&Crate::Manager(&Element),
		Root,
		&Element,
		&Library,
		Active,
		&Crate_Digest,
	));

	let Warm =
		Item::Sync(&Element, &Library, &Crate_Digest).expect("warm sync");

	assert_eq!(Warm, Item::Stats { Pages: 4, Reused: 4, Changed: 0 });

	fs::write(Doc.join("LibraryAlpha/Module/fn.item.html"), "<p>item two</p>")
		.expect("changed item page");

	let Changed_Page = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("changed page sync");

	assert_eq!(Changed_Page, Item::Stats { Pages: 4, Reused: 3, Changed: 1 });

	fs::write(
		Element.Directory.join("Configuration/Source/Module.rs"),
		"pub fn item() -> u32 { 1 }\n",
	)
	.expect("changed module source");

	let Changed_Source = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("changed source sync");

	assert_eq!(Changed_Source, Item::Stats { Pages: 4, Reused: 2, Changed: 2 });

	let Read_Index = || -> Item::Index {
		let Manager = Crate::Manager(&Element);
		let Name = format!("{}.{}", Element.Name, Library.Name);
		Manager
			.Entries()
			.into_iter()
			.find(|Entry| {
				Entry.Namespace == "maintain-documentation-item"
					&& Entry.Name == Name
			})
			.and_then(|Entry| {
				serde_json::from_value::<Item::Index>(Entry.Payload).ok()
			})
			.expect("item index entry")
	};

	// Removing a source file falls back to the crate digest for its pages.
	fs::remove_file(Element.Directory.join("Configuration/Source/Module.rs"))
		.expect("remove module source");

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"LibraryAlpha/Module/fn.item.html",
			&Crate_Digest,
		),
		Crate_Digest
	);

	assert_eq!(
		Item::Source_Digest(
			&Element,
			&Library,
			"src/LibraryAlpha/Module.rs.html",
			&Crate_Digest,
		),
		Crate_Digest
	);

	let Removed_Source = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("removed source sync");

	assert_eq!(Removed_Source, Item::Stats { Pages: 4, Reused: 2, Changed: 2 });

	// Removing an item page drops its row while the remaining rows stay reused.
	let Removed_Page_Bytes =
		fs::read(Doc.join("LibraryAlpha/Module/fn.item.html"))
			.expect("removed item page bytes");

	let Removed_Page_Digest = Hosted::Digest::Bytes::Fn(&Removed_Page_Bytes);

	fs::remove_file(Doc.join("LibraryAlpha/Module/fn.item.html"))
		.expect("remove item page");

	let Removed_Item = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("removed item sync");

	assert_eq!(Removed_Item, Item::Stats { Pages: 3, Reused: 3, Changed: 0 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 3);

	assert!(
		!Index
			.Rows
			.iter()
			.any(|Row| Row.Page == "LibraryAlpha/Module/fn.item.html")
	);

	// Renaming an item page adds a new row and drops the old one.
	fs::write(
		Doc.join("LibraryAlpha/Module/fn.renamed.html"),
		"<p>renamed item</p>",
	)
	.expect("renamed item page");

	let Renamed_Item = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("renamed item sync");

	assert_eq!(Renamed_Item, Item::Stats { Pages: 4, Reused: 3, Changed: 1 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	assert!(
		Index
			.Rows
			.iter()
			.any(|Row| Row.Page == "LibraryAlpha/Module/fn.renamed.html")
	);

	assert!(
		!Index
			.Rows
			.iter()
			.any(|Row| Row.Page == "LibraryAlpha/Module/fn.item.html")
	);

	assert!(Crate::Record(
		&Crate::Manager(&Element),
		Root,
		&Element,
		&Library,
		Active,
		&Crate_Digest,
	));

	let Renamed_Page_Bytes =
		fs::read(Doc.join("LibraryAlpha/Module/fn.renamed.html"))
			.expect("renamed item page bytes");

	let Renamed_Page_Digest = Hosted::Digest::Bytes::Fn(&Renamed_Page_Bytes);

	assert_ne!(Removed_Page_Digest, Renamed_Page_Digest);

	let Manager = Crate::Manager(&Element);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Removed_Page_Digest)
			.is_some()
	);

	let Removed_Object =
		Hosted::Stage::Cache::Object_Path(&Manager, &Removed_Page_Digest)
			.expect("removed page object path");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Removed_Object)
		.expect("open removed page object")
		.set_modified(
			std::time::SystemTime::now() - std::time::Duration::from_secs(600),
		)
		.expect("age removed page object");

	let Gc_Outcome =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("item page gc");

	assert_eq!(Gc_Outcome.Pruned_Item_Markers, 0);

	assert_eq!(Gc_Outcome.Pruned_Crate_Markers, 0);

	assert_eq!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Removed_Page_Digest),
		None
	);

	assert!(
		Hosted::Stage::Cache::Read_Object(&Manager, &Renamed_Page_Digest)
			.is_some()
	);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-documentation-item",
		"Alpha.LibraryAlpha",
		Item::Generator,
		Crate_Digest.as_str(),
	)
	.expect("corrupt item key");

	Manager
		.Write(&Corrupt_Key, &serde_json::json!({ "schema":"foreign" }))
		.expect("write corrupt item index");

	let Corrupt_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("corrupt item gc");

	assert_eq!(Corrupt_Gc.Pruned_Item_Markers, 1);

	assert!(!Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored item sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	let Unsorted = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![
			Item::Row {
				Page: "LibraryAlpha/index.html".to_string(),

				Source_Digest: Crate_Digest.clone(),

				Content_Digest: Crate_Digest.clone(),
			},
			Item::Row {
				Page: "LibraryAlpha/Module/fn.renamed.html".to_string(),

				Source_Digest: Crate_Digest.clone(),

				Content_Digest: Crate_Digest.clone(),
			},
		],
	};

	Manager.Write(&Corrupt_Key, &Unsorted).expect("write unsorted item index");

	let Unsorted_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("unsorted item gc");

	assert_eq!(Unsorted_Gc.Pruned_Item_Markers, 1);

	assert!(!Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored unsorted sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Bad_Digest = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "LibraryAlpha/index.html".to_string(),

			Source_Digest: Crate_Digest.clone(),

			Content_Digest: "not-a-digest".to_string(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Bad_Digest)
		.expect("write bad-digest item index");

	let Bad_Digest_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("bad-digest item gc");

	assert_eq!(Bad_Digest_Gc.Pruned_Item_Markers, 1);

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored bad-digest sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	let Foreign_Page = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "OtherCrate/index.html".to_string(),

			Source_Digest: Crate_Digest.clone(),

			Content_Digest: Crate_Digest.clone(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Foreign_Page)
		.expect("write foreign-page item index");

	let Foreign_Page_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("foreign-page item gc");

	assert_eq!(Foreign_Page_Gc.Pruned_Item_Markers, 1);

	assert!(!Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored foreign-page sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Bad_Extension = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "LibraryAlpha/index.txt".to_string(),

			Source_Digest: Crate_Digest.clone(),

			Content_Digest: Crate_Digest.clone(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Bad_Extension)
		.expect("write bad-extension item index");

	let Bad_Extension_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("bad-extension item gc");

	assert_eq!(Bad_Extension_Gc.Pruned_Item_Markers, 1);

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored bad-extension sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	let Colon_Page = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "LibraryAlpha/C:/escape.html".to_string(),

			Source_Digest: Crate_Digest.clone(),

			Content_Digest: Crate_Digest.clone(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Colon_Page)
		.expect("write colon-page item index");

	let Colon_Page_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("colon-page item gc");

	assert_eq!(Colon_Page_Gc.Pruned_Item_Markers, 1);

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored colon-page sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Traversal_Page = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "LibraryAlpha/../escape.html".to_string(),

			Source_Digest: Crate_Digest.clone(),

			Content_Digest: Crate_Digest.clone(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Traversal_Page)
		.expect("write traversal-page item index");

	let Traversal_Page_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("traversal-page item gc");

	assert_eq!(Traversal_Page_Gc.Pruned_Item_Markers, 1);

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored traversal-page sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Bad_Source_Digest = Item::Index {
		Schema: Item::Schema.to_string(),

		Tree: "Alpha".to_string(),

		Crate: "LibraryAlpha".to_string(),

		Rows: vec![Item::Row {
			Page: "LibraryAlpha/index.html".to_string(),

			Source_Digest: "not-a-digest".to_string(),

			Content_Digest: Crate_Digest.clone(),
		}],
	};

	Manager
		.Write(&Corrupt_Key, &Bad_Source_Digest)
		.expect("write bad-source-digest item index");

	let Bad_Source_Digest_Gc = Gc::Fn(Root, &["Alpha".to_string()])
		.expect("bad-source-digest item gc");

	assert_eq!(Bad_Source_Digest_Gc.Pruned_Item_Markers, 1);

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored bad-source-digest sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	let mut Unsorted_Rows = Read_Index();

	Unsorted_Rows.Rows.reverse();

	Manager
		.Write(&Corrupt_Key, &Unsorted_Rows)
		.expect("write reversed-row item index");

	let Rebuilt = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("reversed-row sync");

	assert_eq!(Rebuilt, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let mut Foreign_Tree = Read_Index();

	Foreign_Tree.Tree = "Beta".to_string();

	Manager
		.Write(&Corrupt_Key, &Foreign_Tree)
		.expect("write foreign-tree item index");

	let Rebuilt = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("foreign-tree sync");

	assert_eq!(Rebuilt, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	Manager
		.Write(&Corrupt_Key, &Foreign_Tree)
		.expect("rewrite foreign-tree item index");

	let Foreign_Tree_Gc =
		Gc::Fn(Root, &["Alpha".to_string()]).expect("foreign-tree item gc");

	assert_eq!(Foreign_Tree_Gc.Pruned_Item_Markers, 1);

	assert!(!Manager.Entries().iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Restored = Item::Sync(&Element, &Library, &Crate_Digest)
		.expect("restored foreign-tree sync");

	assert_eq!(Restored, Item::Stats { Pages: 4, Reused: 0, Changed: 4 });

	let Index = Read_Index();

	assert_eq!(Index.Rows.len(), 4);

	let _ = fs::remove_dir_all(Root);
}

use std::fs;

use ::DocumentationCore::{Scope, Tree};
use LibraryMaintain::Documentation::Render::{Crate, Gc, Item};
