//! # Test::Documentation::Documentation::Render::RenderCrateCache: RenderCrateCache

#[test]
fn Fn() {
	let Root_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-cache",
		"cache",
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

	fs::create_dir_all(Directory.join(Tree::Path).join("doc")).expect("doc");

	let Element = Scope::Struct { Name:"Alpha".to_string(), Directory };

	let Active = "1.0.0-nightly (test)";

	let Targets = Crate::Targets(&Element.Directory).expect("targets");

	let Calls = AtomicUsize::new(0);

	let Log:Mutex<Vec<Vec<String>>> = Mutex::new(Vec::new());

	let Execute = |Directory:&Path,
	               Arguments:&[String]|
	 -> Type<::Runtime::Command::Output::Struct> {
		Calls.fetch_add(1, Ordering::SeqCst);

		Log.lock().expect("log").push(Arguments.to_vec());

		let Doc = Directory.join(Tree::Path).join("doc");

		fs::create_dir_all(&Doc).expect("fake doc");

		let mut Lib = false;

		let mut Selected:Vec<String> = Vec::new();

		let mut Iterator = Arguments.iter();

		while let Some(Argument) = Iterator.next() {
			match Argument.as_str() {
				"--lib" => Lib = true,

				"--bin" => {
					if let Some(Name) = Iterator.next() {
						Selected.push(Name.clone());
					}
				},

				_ => {},
			}
		}

		let Full = !Lib && Selected.is_empty();

		let Wanted:Vec<&str> = Targets
			.iter()
			.filter(|Each| {
				Full || (Each.Kind == Crate::Kind::Lib && Lib)
					|| Selected.iter().any(|Name| Name == &Each.Name)
			})
			.map(|Each| Each.Name.as_str())
			.collect();

		for Name in &Wanted {
			let Crate_Doc = Doc.join(Name);

			fs::create_dir_all(&Crate_Doc).expect("crate doc");

			fs::write(
				Crate_Doc.join("index.html"),
				format!("<p>{} {}</p>", Active, Name),
			)
			.expect("crate index");

			fs::write(
				Crate_Doc.join("fn.item.html"),
				format!("<p>{} item {}</p>", Active, Name),
			)
			.expect("item page");

			let Source_Pages = Doc.join("src").join(Name);

			fs::create_dir_all(&Source_Pages).expect("source doc");

			fs::write(
				Source_Pages.join("Module.rs.html"),
				format!("<p>{} source {}</p>", Active, Name),
			)
			.expect("source page");
		}

		let Listed:Vec<String> = Targets
			.iter()
			.filter(|Each| Doc.join(&Each.Name).is_dir())
			.map(|Each| Each.Name.clone())
			.collect();

		let Entries:Vec<String> =
			Listed.iter().map(|Name| format!("{{\"c\":\"{Name}\"}}")).collect();

		fs::write(
			Doc.join("crates.js"),
			format!("window.ALL_CRATES = [{}];", Entries.join(",")),
		)
		.expect("crates.js");

		let Files:Vec<String> =
			Listed.iter().map(|Name| format!("[\"{Name}\",[]]")).collect();

		fs::write(
			Doc.join("src-files.js"),
			format!("createSource_PagesSidebar([{}]);", Files.join(",")),
		)
		.expect("src-files.js");

		fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
			.expect("root index");

		fs::create_dir_all(Doc.join("search.index")).expect("search index");

		fs::write(
			Doc.join("search.index/root.js"),
			format!("// {} {}", Active, Listed.join(",")),
		)
		.expect("search shard");

		fs::create_dir_all(Doc.join("static.files")).expect("static files");

		fs::write(
			Doc.join("static.files/rustdoc.css"),
			format!("/* {} */", Active),
		)
		.expect("static css");

		Ok(::Runtime::Command::Output::Struct {
			Code:0,

			Stdout:String::new(),

			Stderr:String::new(),
		})
	};

	let Last = |Index:usize| -> Vec<String> {
		Log.lock().expect("log").get(Index).cloned().unwrap_or_default()
	};

	let Has_Flag = |Arguments:&[String], Flag:&str| {
		Arguments.iter().any(|Each| Each.as_str() == Flag)
	};

	let Doc = Element.Directory.join(Tree::Path).join("doc");

	// Cold: no cache entry, full clean + all-target render, _headers, Verify.
	let Cold = Crate::Run(Root, &Element, Active, &Execute).expect("cold");

	assert_eq!(Cold.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	let Cold_Arguments = Last(0);

	assert!(Has_Flag(&Cold_Arguments, "--jobs"));

	assert!(!Has_Flag(&Cold_Arguments, "--lib"));

	assert!(!Has_Flag(&Cold_Arguments, "--bin"));

	assert!(Doc.join("LibraryAlpha/index.html").is_file());

	assert!(Doc.join("Alpha/index.html").is_file());

	let Policy_Text = Policy::Fn(Root).expect("policy");

	assert_eq!(
		fs::read_to_string(Doc.join("_headers")).expect("headers"),
		Policy_Text
	);

	Verify::Fn(Root, std::slice::from_ref(&Element)).expect("verify cold tree");

	// Warm: every crate and shared output is current; no cargo call.
	let Warm = Crate::Run(Root, &Element, Active, &Execute).expect("warm");

	assert_eq!(Warm.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	// A crate source change re-renders only the affected crates with target
	// selection (the binary folds in the library digest).
	fs::write(
		Element.Directory.join("Configuration/Source/Library.rs"),
		"pub fn alpha() -> u32 { 1 }\n",
	)
	.expect("changed lib");

	let Changed =
		Crate::Run(Root, &Element, Active, &Execute).expect("changed");

	assert_eq!(Changed.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	let Changed_Arguments = Last(1);

	assert!(Has_Flag(&Changed_Arguments, "--lib"));

	assert!(Has_Flag(&Changed_Arguments, "--bin"));

	assert!(Changed_Arguments.iter().any(|Each| Each.as_str() == "Alpha"));

	// A non-source Element file change leaves every crate digest unchanged.
	fs::write(
		Element.Directory.join("README.md"),
		"documentation-only change\n",
	)
	.expect("readme");

	let Readme = Crate::Run(Root, &Element, Active, &Execute).expect("readme");

	assert_eq!(Readme.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	// Deleted crate outputs are restored from verified content-addressed
	// objects without running cargo.
	fs::remove_dir_all(Doc.join("LibraryAlpha")).expect("remove crate doc");

	fs::remove_dir_all(Doc.join("src/LibraryAlpha"))
		.expect("remove source doc");

	let Restored =
		Crate::Run(Root, &Element, Active, &Execute).expect("restored");

	assert_eq!(Restored.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Doc.join("LibraryAlpha/index.html").is_file());

	assert!(Doc.join("src/LibraryAlpha/Module.rs.html").is_file());

	// A tampered shared file whose cached object is corrupt forces a full
	// clean + all-target render.
	let Manager = Crate::Manager(&Element);

	let Bytes = fs::read(Doc.join("crates.js")).expect("crates.js bytes");

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Object = Hosted::Stage::Cache::Object_Path(&Manager, &Digest)
		.expect("crates.js object");

	fs::write(&Object, b"corrupt").expect("corrupt object");

	fs::write(Doc.join("crates.js"), "tampered").expect("tamper shared");

	let Rebuilt =
		Crate::Run(Root, &Element, Active, &Execute).expect("rebuilt");

	assert_eq!(Rebuilt.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 3);

	let Rebuilt_Arguments = Last(2);

	assert!(!Has_Flag(&Rebuilt_Arguments, "--lib"));

	assert!(!Has_Flag(&Rebuilt_Arguments, "--bin"));

	let Crates_Text =
		fs::read_to_string(Doc.join("crates.js")).expect("crates.js");

	assert!(Crates_Text.contains("Alpha"));

	assert!(Crates_Text.contains("LibraryAlpha"));

	// A crate directory the manifest no longer declares forces a full clean,
	// so a removed or renamed crate leaves no stale page set behind.
	fs::create_dir_all(Doc.join("Old")).expect("old crate");

	fs::write(Doc.join("Old/index.html"), "<p>old</p>").expect("old page");

	let Pruned = Crate::Run(Root, &Element, Active, &Execute).expect("pruned");

	assert_eq!(Pruned.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	assert!(!Doc.join("Old").exists());

	Verify::Fn(Root, std::slice::from_ref(&Element))
		.expect("verify after rebuild");

	let _ = fs::remove_dir_all(Root);
}

use std::{
	fs,
	path::Path,
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
};

use ::Generator::Runtime::Error::Result::Type;
use LibraryMaintain::Documentation::{
	Policy,
	Render::Crate,
	Scope,
	Tree,
	Verify,
};
