//! # Test::Knowledge::Sync::Sky::Sky_Macro_Emits: The Rust emit reader descends into macro DSL token groups.

/// Reads `Relative.rs` plus every `.rs` file under `Relative/` in sorted order.
///
/// Leading inner doc comments are dropped from each part so the concatenation
/// parses as one Rust module; the emit calls themselves are unchanged.
fn Read_Tree(Root:&Path, Relative:&str) -> String {
	let Base = Root.join(Relative);

	let mut Files = Vec::new();

	let File = Base.with_extension("rs");

	if File.is_file() {
		Files.push(File);
	}

	if Base.is_dir() {
		let mut Stack = vec![Base];

		while let Some(Dir) = Stack.pop() {
			let Ok(Entries) = std::fs::read_dir(&Dir) else {
				continue;
			};

			for Entry in Entries.flatten() {
				let Path = Entry.path();

				if Path.is_dir() {
					Stack.push(Path);
				} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
					Files.push(Path);
				}
			}
		}
	}

	Files.sort();

	let mut Out = String::new();

	for File in Files {
		let Ok(Text) = std::fs::read_to_string(&File) else {
			continue;
		};

		let mut Skipping = true;

		for Line in Text.lines() {
			let Trim = Line.trim_start();

			if Skipping {
				if Trim.is_empty()
					|| Trim.starts_with("//!")
					|| Trim.starts_with("#![")
				{
					continue;
				}

				Skipping = false;
			}

			Out.push_str(Line);

			Out.push('\n');
		}
	}

	Out
}

/// The Rust emit reader descends into macro DSL token groups.
#[test]
fn Fn() {
	let Emits = SkyChannel::Extract::Emit::Rust::Fn(
		concat!(
			"fn f() {\n",
			"	effect!(run_time, {\n",
			"		let _ = handle.emit(\"sky://fixture/macro\", &payload);\n",
			"	});\n",
			"}\n",
		),
		"Fixture.rs",
		&[],
	)
	.expect("the fixture parses");

	assert_eq!(Emits.len(), 1);

	assert_eq!(Emits[0].Name, "sky://fixture/macro");

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Track = Read_Tree(
		&Root,
		"../Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Debug",
	);

	let TrackEmits = SkyChannel::Extract::Emit::Rust::Fn(&Track, "Debug", &[])
		.expect("the track effect file parses");

	assert!(
		TrackEmits.iter().any(|Each| Each.Name == "sky://debug/dap-message"),
		"the effect! body emit is read (got {} emits)",
		TrackEmits.len()
	);
}

use std::path::{Path, PathBuf};

use ::DeriveChannel::{Channel::{Extract, Extract::RouteTable}, Stub};
use ::DeriveHandler::{Handler};
use ::DeriveSkyChannel::{SkyChannel};
use ::Derive::{Define};
