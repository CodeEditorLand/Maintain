//! # Test::Documentation::Documentation::Render::RenderSharedMetadataFallback: RenderSharedMetadataFallback

#[test]
fn RenderSharedMetadataFallback() {
	let Root_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-shared-metadata",
		"fallback",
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

	let Calls = AtomicUsize::new(0);

	let Mode = AtomicUsize::new(0);

	let Execute = |Directory: &Path,
	               Arguments: &[String]|
	 -> Type<::Runtime::Command::Output::Struct> {
		Calls.fetch_add(1, Ordering::SeqCst);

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

		let Current_Mode = Mode.load(Ordering::SeqCst);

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

			let Source_Pages = Doc.join("src").join(Name);

			fs::create_dir_all(&Source_Pages).expect("source doc");

			fs::write(
				Source_Pages.join("Main.rs.html"),
				format!("<p>{} source {}</p>", Active, Name),
			)
			.expect("source page");
		}

		if !Full && Current_Mode == 2 {
			let _ = fs::remove_dir_all(Doc.join("search.index"));

			let _ = fs::remove_dir_all(Doc.join("static.files"));
		}

		let Listed: Vec<String> = match (!Full && Current_Mode == 1) {
			true => Wanted.iter().map(|Name| Name.to_string()).collect(),

			false => {
				Targets
					.iter()
					.filter(|Each| Doc.join(&Each.Name).is_dir())
					.map(|Each| Each.Name.clone())
					.collect()
			},
		};

		let Entries: Vec<String> =
			Listed.iter().map(|Name| format!("{{\"c\":\"{Name}\"}}")).collect();

		if Current_Mode == 7 && !Full {
			let _ = fs::remove_file(Doc.join("crates.js"));
		} else {
			fs::write(
				Doc.join("crates.js"),
				format!("window.ALL_CRATES = [{}];", Entries.join(",")),
			)
			.expect("crates.js");
		}

		let Files: Vec<String> =
			Listed.iter().map(|Name| format!("[\"{Name}\",[]]")).collect();

		if Current_Mode == 9 && !Full {
			let _ = fs::remove_file(Doc.join("src-files.js"));
		} else {
			fs::write(
				Doc.join("src-files.js"),
				format!("createSource_PagesSidebar([{}]);", Files.join(",")),
			)
			.expect("src-files.js");
		}

		if Current_Mode == 8 && !Full {
			let _ = fs::remove_file(Doc.join("index.html"));
		} else {
			fs::write(Doc.join("index.html"), format!("<p>{}</p>", Active))
				.expect("root index");
		}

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

		if Current_Mode == 3 {
			let Legacy: Vec<String> = match Full {
				true => Listed.clone(),

				false => vec!["Alpha".to_string()],
			};

			fs::write(
				Doc.join("search-index.js"),
				format!("// {}", Legacy.join(",")),
			)
			.expect("legacy search index");
		}

		if Current_Mode == 4 {
			let Legacy: Vec<String> = match Full {
				true => Listed.clone(),

				false => vec!["Alpha".to_string()],
			};

			fs::write(
				Doc.join("search-index.json"),
				format!("[{}]", Legacy.join(",")),
			)
			.expect("legacy search index json");
		}

		if Current_Mode == 5 {
			let Shards: Vec<String> = match Full {
				true => Listed.clone(),

				false => vec!["Alpha".to_string()],
			};

			let Crate_Names = Doc.join("search.index/crateNames");

			fs::create_dir_all(&Crate_Names).expect("crate names");

			for Name in &Shards {
				fs::write(
					Crate_Names.join(format!("{Name}.js")),
					format!("// {Name}"),
				)
				.expect("crate shard");
			}
		}

		if Current_Mode == 10 {
			let Crate_Names = Doc.join("search.index/crateNames");

			if Full {
				fs::create_dir_all(&Crate_Names).expect("crate names");

				for Name in &Listed {
					fs::write(
						Crate_Names.join(format!("{Name}.js")),
						format!("// {Name}"),
					)
					.expect("crate shard");
				}
			} else {
				let _ = fs::remove_dir_all(&Crate_Names);

				fs::create_dir_all(&Crate_Names).expect("empty crate names");
			}
		}

		if !Full && Current_Mode == 11 {
			let _ = fs::remove_dir_all(Doc.join("search.index"));

			fs::create_dir_all(Doc.join("search.index"))
				.expect("empty search index");
		}

		if !Full && Current_Mode == 6 {
			let _ = fs::remove_dir_all(Doc.join("static.files"));

			fs::create_dir_all(Doc.join("static.files"))
				.expect("empty static files");
		}

		Ok(::Runtime::Command::Output::Struct {
			Code: 0,

			Stdout: String::new(),

			Stderr: String::new(),
		})
	};

	let Doc = Element.Directory.join(Tree::Path).join("doc");

	Crate::Run(Root, &Element, Active, &Execute).expect("cold");

	assert_eq!(Calls.load(Ordering::SeqCst), 1);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 1; }\n",
	)
	.expect("alpha change");

	let Partial =
		Crate::Run(Root, &Element, Active, &Execute).expect("partial");

	assert_eq!(Partial.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 2);

	assert!(Doc.join("search.index/root.js").is_file());

	assert!(Doc.join("static.files/rustdoc.css").is_file());

	Mode.store(1, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 2; }\n",
	)
	.expect("alpha change");

	let Mismatch =
		Crate::Run(Root, &Element, Active, &Execute).expect("mismatch");

	assert_eq!(Mismatch.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 4);

	let Crates_Text =
		fs::read_to_string(Doc.join("crates.js")).expect("crates.js");

	assert!(Crates_Text.contains("Alpha"));

	assert!(Crates_Text.contains("Beta"));

	Mode.store(2, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 3; }\n",
	)
	.expect("alpha change");

	let Missing =
		Crate::Run(Root, &Element, Active, &Execute).expect("missing");

	assert_eq!(Missing.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 6);

	assert!(Doc.join("search.index/root.js").is_file());

	assert!(Doc.join("static.files/rustdoc.css").is_file());

	Mode.store(3, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 4; }\n",
	)
	.expect("alpha change");

	let Legacy = Crate::Run(Root, &Element, Active, &Execute).expect("legacy");

	assert_eq!(Legacy.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 8);

	assert!(
		fs::read_to_string(Doc.join("search-index.js"))
			.expect("legacy search index")
			.contains("Beta")
	);

	Mode.store(4, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 5; }\n",
	)
	.expect("alpha change");

	let Legacy_JSON =
		Crate::Run(Root, &Element, Active, &Execute).expect("legacy json");

	assert_eq!(Legacy_JSON.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 10);

	assert!(
		fs::read_to_string(Doc.join("search-index.json"))
			.expect("legacy search index json")
			.contains("Beta")
	);

	Mode.store(5, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 6; }\n",
	)
	.expect("alpha change");

	let Crate_Names =
		Crate::Run(Root, &Element, Active, &Execute).expect("crate names");

	assert_eq!(Crate_Names.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 12);

	assert!(Doc.join("search.index/crateNames/Beta.js").is_file());

	Mode.store(6, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 7; }\n",
	)
	.expect("alpha change");

	let Empty_Static =
		Crate::Run(Root, &Element, Active, &Execute).expect("empty static");

	assert_eq!(Empty_Static.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 14);

	assert!(Doc.join("static.files/rustdoc.css").is_file());

	Mode.store(7, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 8; }\n",
	)
	.expect("alpha change");

	let Missing_Crates =
		Crate::Run(Root, &Element, Active, &Execute).expect("missing crates");

	assert_eq!(Missing_Crates.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 16);

	assert!(Doc.join("crates.js").is_file());

	Mode.store(8, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 9; }\n",
	)
	.expect("alpha change");

	let Missing_Index =
		Crate::Run(Root, &Element, Active, &Execute).expect("missing index");

	assert_eq!(Missing_Index.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 18);

	assert!(Doc.join("index.html").is_file());

	Mode.store(9, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 10; }\n",
	)
	.expect("alpha change");

	let Missing_Sources =
		Crate::Run(Root, &Element, Active, &Execute).expect("missing sources");

	assert_eq!(Missing_Sources.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 20);

	assert!(Doc.join("src-files.js").is_file());

	Mode.store(10, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 11; }\n",
	)
	.expect("alpha change");

	let Empty_Crate_Names = Crate::Run(Root, &Element, Active, &Execute)
		.expect("empty crate names");

	assert_eq!(Empty_Crate_Names.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 22);

	assert!(Doc.join("search.index/crateNames/Beta.js").is_file());

	Mode.store(11, Ordering::SeqCst);

	fs::write(
		Element.Directory.join("Alpha/Source/Main.rs"),
		"fn main() { let _ = 12; }\n",
	)
	.expect("alpha change");

	let Empty_Search =
		Crate::Run(Root, &Element, Active, &Execute).expect("empty search");

	assert_eq!(Empty_Search.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 24);

	assert!(Doc.join("search.index/root.js").is_file());

	let Expected =
		Publish::Cache::Expected(Root, "Pair").expect("crate publish manifest");

	Publish::Verify::Fn(Root, &Element, Some(&Expected))
		.expect("crate publish verified");

	let _ = fs::remove_dir_all(Root);
}

use std::{
	fs,
	path::Path,
	sync::atomic::{AtomicUsize, Ordering},
};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render::Crate};
