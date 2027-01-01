//! # Test::Documentation::Documentation::Render::RenderCrateSingleCrate: RenderCrateSingleCrate

#[test]
fn RenderCrateSingleCrate() {
	let Root_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-single",
		"single",
	);

	let Root = Root_Path.as_path();

	let Directory = Root.join("Element/Pair");

	fs::create_dir_all(Directory.join("Alpha/Source")).expect("alpha source");

	fs::create_dir_all(Directory.join("Beta/Source")).expect("beta source");

	fs::write(
		Directory.join("Cargo.toml"),
		"[package]\nname = \"Pair\"\nversion = \"0.1.0\"\nautobins = false\n\n[[bin]]\nname = \"Alpha\"\npath = \"Alpha/Source/Main.rs\"\n\n[[bin]]\nname = \"Beta\"\npath = \"Beta/Source/Main.rs\"\n",
	)
	.expect("manifest");

	fs::write(Directory.join("Alpha/Source/Main.rs"), "fn main() {}\n")
		.expect("alpha");

	fs::write(Directory.join("Beta/Source/Main.rs"), "fn main() {}\n")
		.expect("beta");

	fs::create_dir_all(Directory.join(Tree::Path).join("doc")).expect("doc");

	let Element = Scope::Struct { Name: "Pair".to_string(), Directory };

	let Active = "1.0.0-nightly (test)";

	let Targets = Crate::Targets(&Element.Directory).expect("targets");

	assert_eq!(Targets.len(), 2);

	let Calls = AtomicUsize::new(0);

	let Merge = AtomicBool::new(true);

	let Log: Mutex<Vec<Vec<String>>> = Mutex::new(Vec::new());

	let Execute = |Directory: &Path,
	               Arguments: &[String]|
	 -> Type<::Runtime::Command::Output::Struct> {
		Calls.fetch_add(1, Ordering::SeqCst);

		Log.lock().expect("log").push(Arguments.to_vec());

		let Doc = Directory.join(Tree::Path).join("doc");

		fs::create_dir_all(&Doc).expect("fake doc");

		let mut Selected: Vec<String> = Vec::new();

		let mut Iterator = Arguments.iter();

		while let Some(Argument) = Iterator.next() {
			if Argument.as_str() == "--bin" {
				if let Some(Name) = Iterator.next() {
					Selected.push(Name.clone());
				}
			}
		}

		let Full = Selected.is_empty();

		let Wanted: Vec<&str> = Targets
			.iter()
			.filter(|Each| {
				Full || Selected.iter().any(|Name| Name == &Each.Name)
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
				Source_Pages.join("Main.rs.html"),
				format!("<p>{} source {}</p>", Active, Name),
			)
			.expect("source page");
		}

		let Listed: Vec<String> = if !Merge.load(Ordering::SeqCst) && !Full {
			Wanted.iter().map(|Name| Name.to_string()).collect()
		} else {
			Targets
				.iter()
				.filter(|Each| Doc.join(&Each.Name).is_dir())
				.map(|Each| Each.Name.clone())
				.collect()
		};

		let Entries: Vec<String> =
			Listed.iter().map(|Name| format!("{{\"c\":\"{Name}\"}}")).collect();

		fs::write(
			Doc.join("crates.js"),
			format!("window.ALL_CRATES = [{}];", Entries.join(",")),
		)
		.expect("crates.js");

		let Files: Vec<String> =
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
			Code: 0,

			Stdout: String::new(),

			Stderr: String::new(),
		})
	};

	let Last = |Index: usize| -> Vec<String> {
		Log.lock().expect("log").get(Index).cloned().unwrap_or_default()
	};

	let Has = |Arguments: &[String], Name: &str| {
		Arguments.iter().any(|Each| Each.as_str() == Name)
	};

	let Doc = Element.Directory.join(Tree::Path).join("doc");

	let Cold = Crate::Run(Root, &Element, Active, &Execute).expect("cold");

	assert_eq!(Cold.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	assert!(Doc.join("Alpha/index.html").is_file());

	assert!(Doc.join("Beta/index.html").is_file());

	// Changing one crate re-renders only that crate.
	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 1; }\n",
	)
	.expect("changed alpha");

	let Single = Crate::Run(Root, &Element, Active, &Execute).expect("single");

	assert_eq!(Single.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	let Single_Arguments = Last(1);

	assert!(Has(&Single_Arguments, "--bin"));

	assert!(Has(&Single_Arguments, "Alpha"));

	assert!(!Has(&Single_Arguments, "Beta"));

	assert!(Doc.join("Beta/index.html").is_file());

	assert!(Doc.join("Beta/fn.item.html").is_file());

	// When a partial render does not merge shared crate metadata, the pass
	// falls back to a full clean + all-target render so every crate is listed.
	Merge.store(false, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Beta/Source/Main.rs"),
		"fn main() { let _ = 2; }\n",
	)
	.expect("changed beta");

	let Fallback =
		Crate::Run(Root, &Element, Active, &Execute).expect("fallback");

	assert_eq!(Fallback.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	let Partial_Arguments = Last(2);

	assert!(Has(&Partial_Arguments, "--bin"));

	assert!(Has(&Partial_Arguments, "Beta"));

	assert!(!Has(&Partial_Arguments, "Alpha"));

	let Full_Arguments = Last(3);

	assert!(!Has(&Full_Arguments, "--bin"));

	let Crates_Text =
		fs::read_to_string(Doc.join("crates.js")).expect("crates.js");

	assert!(Crates_Text.contains("Alpha"));

	assert!(Crates_Text.contains("Beta"));

	assert!(Doc.join("Alpha/index.html").is_file());

	assert!(Doc.join("Beta/index.html").is_file());

	Verify::Fn(Root, std::slice::from_ref(&Element)).expect("verify");

	let _ = fs::remove_dir_all(Root);
}

use std::{
	fs,
	path::Path,
	sync::{
		Mutex,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Scope, Tree};
use LibraryMaintain::Documentation::{Render::Crate, Verify};
