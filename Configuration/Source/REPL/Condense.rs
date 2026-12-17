//! # REPL::Condense: one deliberate pass - regenerate and record (internal)
//!
//! ## What this is
//!
//! The internal finalize step: run the projection (`Store::Projector::Fn`) and
//! append a `Store::Change` row for every projection file whose bytes changed.
//! It is not a REPL command: the REPL exposes store and kernel internals only,
//! and condensing is an internal tick/trigger, not an operator capability.
//!
//! ## Why it exists
//!
//! A development session is exploratory: it reads the store, reduces and
//! projects and writes nothing to git. Nothing becomes commit-able by
//! accident - an internal trigger turns the current derivation into stored
//! rows.
//!
//! ## What it refuses
//!
//! - An unchanged projection: a file whose rendered bytes equal what was on
//!   disk before the run gets no `Change` row.
//! - A whole-tree sweep: only projection files (`Model/*.md` under the target)
//!   that the run changed get a row; nothing else in the work tree is touched.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

/// Regenerate `Element`'s projections, record the changed ones.
pub fn Fn(Store:&Path, Element:&str, Predicate:&str) -> Result<(), String> {
	let Root = M!(crate::Runtime::Root::Resolve::Fn() |> Text)?;

	let Dir = match Element {
		"Store" => Root.join("Shared").join("Store"),

		"all" | "All" => Root.clone(),

		Other => Root.join("Element").join(Other),
	};

	let Root = Root.canonicalize().unwrap_or(Root);

	let Before = Snapshot(&Dir, Element, &Root);

	let Files = Store::Projector::Fn(Store, Element, &Dir)?;

	let mut Changed:Vec<(PathBuf, String)> = Vec::new();

	for At in &Files {
		let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

		let Text = match std::fs::read_to_string(&Key) {
			Ok(Each) => Each,

			Err(_) => continue,
		};

		let After = Store::Model::Digest_Of(&Text);

		match Before.get(&Key) {
			Some(Was) => {
				if *Was == After {
					continue;
				}
			},

			None => {},
		}

		let Was =
			Before.get(&Key).cloned().unwrap_or_else(|| String::from("absent"));

		Changed.push((Key, Was));
	}

	if Changed.is_empty() {
		println!("condense {Element}: nothing changed");

		return Ok(());
	}

	let At_Date = chrono::Utc::now().format("%Y-%m-%d").to_string();

	let mut Rows = 0usize;

	for (Key, Was) in &Changed {
		let Relative = match Key.strip_prefix(&Root) {
			Ok(Each) => Each.to_string_lossy().replace('\\', "/"),

			Err(_) => continue,
		};

		Store::Change::Landed(
			Store,
			&Root,
			&Relative,
			Was,
			Predicate,
			"Store::Model::Gate",
			"landed",
			&At_Date,
		)?;

		Rows += 1;
	}

	println!("condense {Element}: {Rows} change row(s)");

	Ok(())
}

/// Digest every `Model/*.md` file that can exist before the run.
fn Snapshot(Dir:&Path, Element:&str, Root:&Path) -> BBTreeMap<PathBuf, String> {
	let mut Out:BBTreeMap<PathBuf, String> = BBTreeMap::new();

	match Element {
		"all" | "All" => {
			match std::fs::read_dir(Root.join("Element")) {
				Ok(Entries) => {
					for Each in Entries.flatten() {
						Snapshot_Dir(&Each.path().join("Model"), &mut Out);
					}
				},

				Err(_) => {},
			}

			Snapshot_Dir(
				&Root.join("Shared").join("Store").join("Model"),
				&mut Out,
			);
		},

		_ => {
			Snapshot_Dir(&Dir.join("Model"), &mut Out);
		},
	}

	Out
}

/// Digest every Markdown file in one Model directory.
fn Snapshot_Dir(Model:&Path, Out:&mut BBTreeMap<PathBuf, String>) {
	let Ok(Entries) = std::fs::read_dir(Model) else {
		return;
	};

	for Each in Entries.flatten() {
		let At = Each.path();

		if (At).extension().and_then(|Each| Each.to_str()) != Some("md") {
			continue;
		}

		match std::fs::read_to_string(&At) {
			Ok(Text) => {
				let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

				Out.insert(Key, Store::Model::Digest_Of(&Text));
			},

			Err(_) => {},
		}
	}
}
