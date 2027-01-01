//! # Test::Documentation::Documentation::Render::RenderCrateCache: RenderCrateCache

#[test]
fn RenderCrateCache() {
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

	let Element = Scope::Struct { Name: "Alpha".to_string(), Directory };

	let Active = "1.0.0-nightly (test)";

	let Calls = AtomicUsize::new(0);

	let Log: Mutex<Vec<Vec<String>>> = Mutex::new(Vec::new());

	let Execute = |Directory: &Path,
	               Arguments: &[String]|
	 -> Type<::Runtime::Command::Output::Struct> {
		let Targets = Crate::Targets(Directory).expect("targets");

		Calls.fetch_add(1, Ordering::SeqCst);

		Log.lock().expect("log").push(Arguments.to_vec());

		let Doc = Directory.join(Tree::Path).join("doc");

		fs::create_dir_all(&Doc).expect("fake doc");

		let mut Lib = false;

		let mut Selected: Vec<String> = Vec::new();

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

		let Wanted: Vec<&str> = Targets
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

		let Listed: Vec<String> = Targets
			.iter()
			.filter(|Each| Doc.join(&Each.Name).is_dir())
			.map(|Each| Each.Name.clone())
			.collect();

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

	let Has_Flag = |Arguments: &[String], Flag: &str| {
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

	// Removing a crate target from the manifest forces a full clean and render
	// of the remaining targets, leaving no removed crate pages behind.
	fs::write(
		Element.Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("manifest without bin");

	let Removed_Target =
		Crate::Run(Root, &Element, Active, &Execute).expect("removed target");

	assert_eq!(Removed_Target.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 5);

	let Removed_Arguments = Last(4);

	assert!(!Has_Flag(&Removed_Arguments, "--lib"));

	assert!(!Has_Flag(&Removed_Arguments, "--bin"));

	assert!(!Doc.join("Alpha").exists());

	assert!(Doc.join("LibraryAlpha/index.html").is_file());

	let Removed_Crates =
		fs::read_to_string(Doc.join("crates.js")).expect("crates.js removed");

	assert!(Removed_Crates.contains("LibraryAlpha"));

	assert!(!Removed_Crates.contains("\"Alpha\""));

	Verify::Fn(Root, std::slice::from_ref(&Element))
		.expect("verify after target removal");

	let Removed_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc removed target");

	assert_eq!(Removed_Gc.Pruned_Item_Markers, 1);

	assert_eq!(Removed_Gc.Pruned_Crate_Markers, 1);

	let Manager = Crate::Manager(&Element);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	assert!(!Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.Alpha"
	}));

	assert!(!Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.Alpha"
	}));

	// Renaming a crate target leaves the old crate name undeclared, forcing a
	// full clean and render of the new target with no stale old pages.
	fs::write(
		Element.Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n\n[[bin]]\nname = \"Renamed\"\npath = \"Configuration/Source/Main.rs\"\n",
	)
	.expect("manifest with renamed bin");

	let Renamed =
		Crate::Run(Root, &Element, Active, &Execute).expect("renamed target");

	assert_eq!(Renamed.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 6);

	let Renamed_Arguments = Last(5);

	assert!(!Has_Flag(&Renamed_Arguments, "--lib"));

	assert!(!Has_Flag(&Renamed_Arguments, "--bin"));

	assert!(!Doc.join("Alpha").exists());

	assert!(Doc.join("Renamed/index.html").is_file());

	assert!(Doc.join("src/Renamed/Module.rs.html").is_file());

	let Renamed_Crates =
		fs::read_to_string(Doc.join("crates.js")).expect("crates.js renamed");

	assert!(Renamed_Crates.contains("\"Renamed\""));

	assert!(!Renamed_Crates.contains("\"Alpha\""));

	let Renamed_Warm =
		Crate::Run(Root, &Element, Active, &Execute).expect("renamed warm");

	assert_eq!(Renamed_Warm.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 6);

	Verify::Fn(Root, std::slice::from_ref(&Element))
		.expect("verify after rebuild");

	let Renamed_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc renamed target");

	assert_eq!(Renamed_Gc.Pruned_Item_Markers, 0);

	assert_eq!(Renamed_Gc.Pruned_Crate_Markers, 0);

	// Removing every crate target makes the tree target-less; GC prunes all
	// remaining crate markers, item indexes and the shared metadata marker.
	fs::write(
		Element.Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n",
	)
	.expect("manifest without targets");

	let Empty =
		Crate::Run(Root, &Element, Active, &Execute).expect("empty targets");

	assert_eq!(Empty.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 7);

	let Empty_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc empty targets");

	assert_eq!(Empty_Gc.Pruned_Crate_Markers, 2);

	assert_eq!(Empty_Gc.Pruned_Shared_Markers, 1);

	assert_eq!(Empty_Gc.Pruned_Item_Markers, 2);

	assert!(Crate::Manager(&Element).Entries().is_empty());

	// Re-adding a crate target after GC renders it fresh and records a valid
	// item index.
	fs::write(
		Element.Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"LibraryAlpha\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("manifest restored lib");

	let Restored_Target =
		Crate::Run(Root, &Element, Active, &Execute).expect("restored target");

	assert_eq!(Restored_Target.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 8);

	assert!(Doc.join("LibraryAlpha/index.html").is_file());

	let Restored_Entries = Crate::Manager(&Element).Entries();

	assert!(Restored_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Restored_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc restored target");

	assert_eq!(Restored_Gc.Pruned_Item_Markers, 0);

	assert_eq!(Restored_Gc.Pruned_Crate_Markers, 0);

	// A corrupt crate marker for an existing target is evicted by GC and the
	// next render records a valid marker again.
	let Corrupt_Marker_Key = Hosted::Cache::Key::Key::Of(
		"maintain-documentation-crate",
		"Alpha.LibraryAlpha",
		"corrupt-producer",
		"corrupt-source",
	)
	.expect("corrupt marker key");

	Crate::Manager(&Element)
		.Write(&Corrupt_Marker_Key, &serde_json::json!({ "test":true }))
		.expect("write corrupt crate marker");

	let Corrupt_Marker_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc corrupt crate marker");

	assert_eq!(Corrupt_Marker_Gc.Pruned_Crate_Markers, 1);

	assert!(!Crate::Manager(&Element).Entries().iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	let Rerendered = Crate::Run(Root, &Element, Active, &Execute)
		.expect("rerendered after corrupt marker");

	assert_eq!(Rerendered.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 9);

	let Rerendered_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc after rerender");

	assert_eq!(Rerendered_Gc.Pruned_Crate_Markers, 0);

	// A corrupt shared metadata marker is evicted too; the next run misses the
	// shared cache and records a valid marker again.
	let Corrupt_Shared_Key = Hosted::Cache::Key::Key::Of(
		"maintain-documentation-crate",
		"Alpha.shared.metadata",
		"corrupt-producer",
		"corrupt-source",
	)
	.expect("corrupt shared key");

	Crate::Manager(&Element)
		.Write(&Corrupt_Shared_Key, &serde_json::json!({ "test":true }))
		.expect("write corrupt shared marker");

	let Corrupt_Shared_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc corrupt shared marker");

	assert_eq!(Corrupt_Shared_Gc.Pruned_Shared_Markers, 1);

	let Shared_Rerendered = Crate::Run(Root, &Element, Active, &Execute)
		.expect("rerendered after corrupt shared marker");

	assert_eq!(Shared_Rerendered.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 10);

	let Shared_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc after shared rerender");

	assert_eq!(Shared_Gc.Pruned_Shared_Markers, 0);

	// A structurally valid marker for the existing target with the wrong stage
	// name or an output path outside the Element's doc tree is evicted too.
	let Canonical_Digest = "0".repeat(64);

	let Marker_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		"Alpha.LibraryAlpha",
		Crate::Generator,
	)
	.With_Input(&Canonical_Digest)
	.With_Configuration(&Canonical_Digest);

	let Marker_Key = Marker_Identity.Key().expect("marker identity key");

	let Marker_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Marker_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Marker_Outputs);

	let Wrong_Stage = Hosted::Stage::Cache::Marker::New(
		"Other.Stage",
		&Marker_Identity,
		&Marker_Output_Digest,
		Marker_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Wrong_Stage)
		.expect("write wrong-stage crate marker");

	let Wrong_Stage_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc wrong-stage crate marker");

	assert_eq!(Wrong_Stage_Gc.Pruned_Crate_Markers, 1);

	let Wrong_At_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Other/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Wrong_At_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Wrong_At_Outputs);

	let Wrong_At = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Marker_Identity,
		&Wrong_At_Digest,
		Wrong_At_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Wrong_At)
		.expect("write wrong-At crate marker");

	let Wrong_At_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc wrong-At crate marker");

	assert_eq!(Wrong_At_Gc.Pruned_Crate_Markers, 1);

	// A valid marker whose output belongs to another crate target inside the
	// same Element doc tree is evicted as well.
	let Wrong_Owner_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/Alpha"),

		Digest: "0".repeat(64),
	}];

	let Wrong_Owner_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Wrong_Owner_Outputs);

	let Wrong_Owner = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Marker_Identity,
		&Wrong_Owner_Digest,
		Wrong_Owner_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Wrong_Owner)
		.expect("write wrong-owner crate marker");

	let Wrong_Owner_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc wrong-owner crate marker");

	assert_eq!(Wrong_Owner_Gc.Pruned_Crate_Markers, 1);

	// A marker from a foreign generator is evicted even when its own identity
	// is self-consistent and its stage and outputs are otherwise valid.
	let Foreign_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		"Alpha.LibraryAlpha",
		"Foreign.Documentation.Crate@9",
	)
	.With_Input(&Canonical_Digest)
	.With_Configuration(&Canonical_Digest);

	let Foreign_Key = Foreign_Identity.Key().expect("foreign generator key");

	let Foreign_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Foreign_Digest = Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs);

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Foreign_Identity,
		&Foreign_Digest,
		Foreign_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Foreign_Key, &Foreign_Marker)
		.expect("write foreign-generator crate marker");

	let Foreign_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc foreign-generator crate marker");

	assert_eq!(Foreign_Gc.Pruned_Crate_Markers, 1);

	// A marker whose identity digests are not canonical is evicted too.
	let Noncanonical_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		"Alpha.LibraryAlpha",
		Crate::Generator,
	)
	.With_Input("test-input")
	.With_Configuration(&Canonical_Digest);

	let Noncanonical_Key =
		Noncanonical_Identity.Key().expect("non-canonical identity key");

	let Noncanonical_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Noncanonical_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Noncanonical_Outputs);

	let Noncanonical_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Noncanonical_Identity,
		&Noncanonical_Digest,
		Noncanonical_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Noncanonical_Key, &Noncanonical_Marker)
		.expect("write non-canonical crate marker");

	let Noncanonical_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc non-canonical crate marker");

	assert_eq!(Noncanonical_Gc.Pruned_Crate_Markers, 1);

	// A shared marker whose output is a crate directory instead of a shared
	// metadata file/directory is evicted too.
	let Shared_Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-documentation-crate",
		"Alpha.shared.metadata",
		Crate::Generator,
	)
	.With_Input(&Canonical_Digest)
	.With_Configuration(&Canonical_Digest);

	let Shared_Key = Shared_Identity.Key().expect("shared marker key");

	let Wrong_Shared_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Wrong_Shared_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Wrong_Shared_Outputs);

	let Wrong_Shared = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared.metadata",
		&Shared_Identity,
		&Wrong_Shared_Digest,
		Wrong_Shared_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Shared_Key, &Wrong_Shared)
		.expect("write wrong-owner shared marker");

	let Wrong_Shared_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc wrong-owner shared marker");

	assert_eq!(Wrong_Shared_Gc.Pruned_Shared_Markers, 1);

	// A marker that repeats the same owned output row is evicted too.
	let Duplicate_Outputs = vec![
		Hosted::Stage::Cache::Output {
			At: String::from(
				"Element/Alpha/Documentation/Rust/doc/LibraryAlpha",
			),

			Digest: "0".repeat(64),
		},
		Hosted::Stage::Cache::Output {
			At: String::from(
				"Element/Alpha/Documentation/Rust/doc/LibraryAlpha",
			),

			Digest: "0".repeat(64),
		},
	];

	let Duplicate_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Duplicate_Outputs);

	let Duplicate_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Marker_Identity,
		&Duplicate_Digest,
		Duplicate_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Duplicate_Marker)
		.expect("write duplicate-output crate marker");

	let Duplicate_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc duplicate-output crate marker");

	assert_eq!(Duplicate_Gc.Pruned_Crate_Markers, 1);

	// A marker missing its required crate directory output is evicted too.
	let Partial_Crate_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from(
			"Element/Alpha/Documentation/Rust/doc/src/LibraryAlpha",
		),

		Digest: "0".repeat(64),
	}];

	let Partial_Crate_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Partial_Crate_Outputs);

	let Partial_Crate = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Marker_Identity,
		&Partial_Crate_Digest,
		Partial_Crate_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Partial_Crate)
		.expect("write partial crate marker");

	let Partial_Crate_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc partial crate marker");

	assert_eq!(Partial_Crate_Gc.Pruned_Crate_Markers, 1);

	// A shared marker missing required shared metadata outputs is evicted too.
	let Partial_Shared_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/crates.js"),

		Digest: "0".repeat(64),
	}];

	let Partial_Shared_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Partial_Shared_Outputs);

	let Partial_Shared = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared.metadata",
		&Shared_Identity,
		&Partial_Shared_Digest,
		Partial_Shared_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Shared_Key, &Partial_Shared)
		.expect("write partial shared marker");

	let Partial_Shared_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc partial shared marker");

	assert_eq!(Partial_Shared_Gc.Pruned_Shared_Markers, 1);

	// A marker that lists the required crate directory but omits the existing
	// owned source-doc directory is evicted too.
	let Omitted_Crate_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("Element/Alpha/Documentation/Rust/doc/LibraryAlpha"),

		Digest: "0".repeat(64),
	}];

	let Omitted_Crate_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Omitted_Crate_Outputs);

	let Omitted_Crate = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.LibraryAlpha",
		&Marker_Identity,
		&Omitted_Crate_Digest,
		Omitted_Crate_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Marker_Key, &Omitted_Crate)
		.expect("write omitted-output crate marker");

	let Omitted_Crate_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc omitted-output crate marker");

	assert_eq!(Omitted_Crate_Gc.Pruned_Crate_Markers, 1);

	// A shared marker that lists the required metadata outputs but omits the
	// existing shared source directory is evicted too.
	let Omitted_Shared_Outputs: Vec<Hosted::Stage::Cache::Output> = [
		"crates.js",
		"src-files.js",
		"index.html",
		"search.index",
		"static.files",
	]
	.into_iter()
	.map(|Name| {
		Hosted::Stage::Cache::Output {
			At: format!("Element/Alpha/Documentation/Rust/doc/{Name}"),

			Digest: "0".repeat(64),
		}
	})
	.collect();

	let Omitted_Shared_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Omitted_Shared_Outputs);

	let Omitted_Shared = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared.metadata",
		&Shared_Identity,
		&Omitted_Shared_Digest,
		Omitted_Shared_Outputs,
	);

	Crate::Manager(&Element)
		.Write(&Shared_Key, &Omitted_Shared)
		.expect("write omitted-output shared marker");

	let Omitted_Shared_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc omitted-output shared marker");

	assert_eq!(Omitted_Shared_Gc.Pruned_Shared_Markers, 1);

	let Marker_Rerendered = Crate::Run(Root, &Element, Active, &Execute)
		.expect("rerendered after wrong marker fields");

	assert_eq!(Marker_Rerendered.Code, 0);

	assert_eq!(Calls.load(Ordering::SeqCst), 11);

	let Marker_Rerendered_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc after wrong marker fields");

	assert_eq!(Marker_Rerendered_Gc.Pruned_Crate_Markers, 0);

	assert_eq!(Marker_Rerendered_Gc.Pruned_Shared_Markers, 0);

	// A malformed manifest leaves the cache intact instead of looking
	// target-less.
	fs::write(Element.Directory.join("Cargo.toml"), "not = [valid toml\n")
		.expect("malformed manifest");

	let Malformed_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Root,
		&["Alpha".to_string()],
	)
	.expect("gc malformed manifest");

	assert_eq!(Malformed_Gc.Pruned_Crate_Markers, 0);

	assert_eq!(Malformed_Gc.Pruned_Item_Markers, 0);

	assert_eq!(Malformed_Gc.Pruned_Shared_Markers, 0);

	let Malformed_Entries = Crate::Manager(&Element).Entries();

	assert!(Malformed_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	assert!(Malformed_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.shared.metadata"
	}));

	assert!(Malformed_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-item"
			&& Entry.Name == "Alpha.LibraryAlpha"
	}));

	// A crate target whose name starts with `shared` is still a crate, so its
	// valid marker is retained instead of being misclassified as shared.
	let Shared_Prefix_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-cache",
		"shared-prefix",
	);

	let Shared_Prefix_Root = Shared_Prefix_Path.as_path();

	let Shared_Prefix_Directory = Shared_Prefix_Root.join("Element/Alpha");

	fs::create_dir_all(Shared_Prefix_Directory.join("Configuration/Source"))
		.expect("shared-prefix source");

	fs::create_dir_all(
		Shared_Prefix_Directory
			.join(Tree::Path)
			.join("doc")
			.join("shared_core"),
	)
	.expect("shared-prefix doc");

	fs::write(
		Shared_Prefix_Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"shared_core\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("shared-prefix manifest");

	fs::write(
		Shared_Prefix_Directory.join("Configuration/Source/Library.rs"),
		"pub fn shared_core() {}\n",
	)
	.expect("shared-prefix lib");

	fs::write(
		Shared_Prefix_Directory
			.join(Tree::Path)
			.join("doc")
			.join("shared_core")
			.join("index.html"),
		"<p>shared core</p>",
	)
	.expect("shared-prefix page");

	let Shared_Prefix_Element = Scope::Struct {
		Name: "Alpha".to_string(),

		Directory: Shared_Prefix_Directory,
	};

	let Shared_Prefix_Targets =
		Crate::Targets(&Shared_Prefix_Element.Directory)
			.expect("shared-prefix targets");

	let Shared_Prefix_Target = Shared_Prefix_Targets
		.iter()
		.find(|Each| Each.Name == "shared_core")
		.expect("shared-prefix target");

	let Shared_Prefix_Identity = Crate::Identity(
		&Shared_Prefix_Element,
		Shared_Prefix_Target,
		Active,
		&Canonical_Digest,
	);

	let Shared_Prefix_Outputs = Crate::Outputs(
		Shared_Prefix_Root,
		&Shared_Prefix_Element,
		Shared_Prefix_Target,
	);

	assert!(!Shared_Prefix_Outputs.is_empty());

	let Shared_Prefix_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Shared_Prefix_Outputs);

	let Shared_Prefix_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared_core",
		&Shared_Prefix_Identity,
		&Shared_Prefix_Output_Digest,
		Shared_Prefix_Outputs,
	);

	let Shared_Prefix_Key =
		Shared_Prefix_Identity.Key().expect("shared-prefix key");

	Crate::Manager(&Shared_Prefix_Element)
		.Write(&Shared_Prefix_Key, &Shared_Prefix_Marker)
		.expect("write shared-prefix crate marker");

	let Shared_Prefix_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Shared_Prefix_Root,
		&["Alpha".to_string()],
	)
	.expect("gc shared-prefix crate marker");

	assert_eq!(Shared_Prefix_Gc.Pruned_Crate_Markers, 0);

	assert_eq!(Shared_Prefix_Gc.Pruned_Shared_Markers, 0);

	assert!(Crate::Manager(&Shared_Prefix_Element).Entries().iter().any(
		|Entry| {
			Entry.Namespace == "maintain-documentation-crate"
				&& Entry.Name == "Alpha.shared_core"
		}
	));

	let _ = fs::remove_dir_all(Shared_Prefix_Root);

	// A crate target literally named `shared` coexists with the shared metadata
	// marker because the shared suffix is dot-separated and cannot collide.
	let Shared_Name_Path = TestSupport::Scratch::Dir::Fn(
		"maintain-documentation-crate-cache",
		"shared-name",
	);

	let Shared_Name_Root = Shared_Name_Path.as_path();

	let Shared_Name_Directory = Shared_Name_Root.join("Element/Alpha");

	fs::create_dir_all(Shared_Name_Directory.join("Configuration/Source"))
		.expect("shared-name source");

	let Shared_Name_Doc = Shared_Name_Directory.join(Tree::Path).join("doc");

	fs::create_dir_all(Shared_Name_Doc.join("shared"))
		.expect("shared-name crate doc");

	fs::create_dir_all(Shared_Name_Doc.join("search.index"))
		.expect("shared-name search index");

	fs::create_dir_all(Shared_Name_Doc.join("static.files"))
		.expect("shared-name static files");

	fs::write(
		Shared_Name_Directory.join("Cargo.toml"),
		"[package]\nname = \"Alpha\"\nversion = \"0.1.0\"\nautobins = false\n\n[lib]\nname = \"shared\"\npath = \"Configuration/Source/Library.rs\"\n",
	)
	.expect("shared-name manifest");

	fs::write(
		Shared_Name_Directory.join("Configuration/Source/Library.rs"),
		"pub fn shared() {}\n",
	)
	.expect("shared-name lib");

	fs::write(Shared_Name_Doc.join("shared/index.html"), "<p>shared crate</p>")
		.expect("shared-name crate page");

	fs::write(Shared_Name_Doc.join("crates.js"), "window.ALL_CRATES = [];")
		.expect("shared-name crates");

	fs::write(
		Shared_Name_Doc.join("src-files.js"),
		"createSource_PagesSidebar([]);",
	)
	.expect("shared-name src-files");

	fs::write(Shared_Name_Doc.join("index.html"), "<p>shared index</p>")
		.expect("shared-name index");

	fs::write(Shared_Name_Doc.join("search.index/root.js"), "// shared search")
		.expect("shared-name search shard");

	fs::write(Shared_Name_Doc.join("static.files/rustdoc.css"), "/* shared */")
		.expect("shared-name static file");

	let Shared_Name_Element = Scope::Struct {
		Name: "Alpha".to_string(),

		Directory: Shared_Name_Directory,
	};

	let Shared_Name_Targets = Crate::Targets(&Shared_Name_Element.Directory)
		.expect("shared-name targets");

	let Shared_Name_Target = Shared_Name_Targets
		.iter()
		.find(|Each| Each.Name == "shared")
		.expect("shared-name target");

	let Shared_Crate_Identity = Crate::Identity(
		&Shared_Name_Element,
		Shared_Name_Target,
		Active,
		&Canonical_Digest,
	);

	let Shared_Crate_Outputs = Crate::Outputs(
		Shared_Name_Root,
		&Shared_Name_Element,
		Shared_Name_Target,
	);

	assert!(!Shared_Crate_Outputs.is_empty());

	let Shared_Crate_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Shared_Crate_Outputs);

	let Shared_Crate_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared",
		&Shared_Crate_Identity,
		&Shared_Crate_Output_Digest,
		Shared_Crate_Outputs,
	);

	let Shared_Crate_Key =
		Shared_Crate_Identity.Key().expect("shared crate key");

	Crate::Manager(&Shared_Name_Element)
		.Write(&Shared_Crate_Key, &Shared_Crate_Marker)
		.expect("write shared crate marker");

	let Shared_Metadata_Identity =
		Crate::Shared_Identity(&Shared_Name_Element, Active);

	let Shared_Metadata_Outputs =
		Crate::Shared_Outputs(Shared_Name_Root, &Shared_Name_Element);

	assert_eq!(Shared_Metadata_Outputs.len(), 5);

	let Shared_Metadata_Output_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&Shared_Metadata_Outputs);

	let Shared_Metadata_Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Documentation.Crate.Alpha.shared.metadata",
		&Shared_Metadata_Identity,
		&Shared_Metadata_Output_Digest,
		Shared_Metadata_Outputs,
	);

	let Shared_Metadata_Key =
		Shared_Metadata_Identity.Key().expect("shared metadata key");

	Crate::Manager(&Shared_Name_Element)
		.Write(&Shared_Metadata_Key, &Shared_Metadata_Marker)
		.expect("write shared metadata marker");

	let Shared_Name_Gc = LibraryMaintain::Documentation::Render::Gc::Fn(
		Shared_Name_Root,
		&["Alpha".to_string()],
	)
	.expect("gc shared-name markers");

	assert_eq!(Shared_Name_Gc.Pruned_Crate_Markers, 0);

	assert_eq!(Shared_Name_Gc.Pruned_Shared_Markers, 0);

	let Shared_Name_Entries = Crate::Manager(&Shared_Name_Element).Entries();

	assert!(Shared_Name_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.shared"
	}));

	assert!(Shared_Name_Entries.iter().any(|Entry| {
		Entry.Namespace == "maintain-documentation-crate"
			&& Entry.Name == "Alpha.shared.metadata"
	}));

	let _ = fs::remove_dir_all(Shared_Name_Root);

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
use ::DocumentationCore::{Policy, Scope, Tree};
use LibraryMaintain::Documentation::{Render::Crate, Verify};
