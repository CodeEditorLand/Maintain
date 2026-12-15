//! # REPL::Condense: one deliberate pass - regenerate, record, commit
//!
//! ## What this is
//!
//! The explicit finalize step of a development session: `condense <Element>`
//! runs the projection (`Store::Projector::Fn`), appends a `Store::Change`
//! row for every projection file whose bytes changed, and commits exactly
//! those files with `CommitREPL` (`Store <Store@Editor.Land>`, static commit).
//!
//! ## Why it exists
//!
//! A launched REPL session is exploratory: it reads the store, reduces,
//! projects without committing, and writes nothing to git. Nothing becomes
//! commit-able by accident - only an explicit `condense` turns the current
//! derivation into stored rows and one commit of the touched files.
//!
//! ## What it refuses
//!
//! - An unchanged projection: a file whose rendered bytes equal what was on
//!   disk before the run gets no `Change` row and is not committed.
//! - A whole-tree sweep: only projection files (`Model/*.md` under the target)
//!   that the run changed or that are already dirty in the repository enter the
//!   commit; nothing else in the work tree is staged or committed.
//! - A push: the commit is local, exactly as `CommitREPL` makes it.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

/// Regenerate `Element`'s projections, record the changed ones, commit them.
pub fn Fn(Store:&Path, Element:&str, Predicate:&str) -> Result<(), String> {
	let Root = crate::Runtime::Root::Resolve::Fn()
		.map_err(|Each| format!("{Each}"))?;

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

	// A projection file that is already dirty in the repository (for example
	// after a Model test regenerated it) is still a projection this command
	// owns: include it so `condense` can commit it.
	if let Ok(Target) = crate::Repository::Open::Fn(&Dir) {
		if let Ok(Handle) = crate::Repository::Handle::Fn(&Target) {
			let mut Options = git2::StatusOptions::new();

			Options.include_untracked(true).recurse_untracked_dirs(true);

			if let Ok(Statuses) = Handle.statuses(Some(&mut Options)) {
				for Entry in Statuses.iter() {
					let Ok(Path) = Entry.path() else {
						continue;
					};

					let At = Target.Path.join(Path);

					let Is_Model = At
						.extension()
						.is_some_and(|Each| Each == "md")
						&& At
							.components()
							.any(|Each| Each.as_os_str() == "Model");

					if !Is_Model || !At.starts_with(&Dir) {
						continue;
					}

					let Key =
						At.canonicalize().unwrap_or_else(|_| At.clone());

					if !Changed.iter().any(|(One, _)| *One == Key) {
						let Was = Before
							.get(&Key)
							.cloned()
							.unwrap_or_else(|| String::from("absent"));

						Changed.push((Key, Was));
					}
				}
			}
		}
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

	let Paths:Vec<PathBuf> = Changed.into_iter().map(|(At, _)| At).collect();

	let Message = format!("condense({Element}): {Rows} file(s)");

	match crate::REPL::CommitREPL::Files(&Paths, &Message) {
		Ok(Lines) => {
			for Each in Lines {
				println!("{Each}");
			}
		},

		Err(Why) => println!("condense: commit refused: {Why}"),
	}

	Ok(())
}

/// Digest every `Model/*.md` file that can exist before the run.
fn Snapshot(Dir:&Path, Element:&str, Root:&Path) -> BTreeMap<PathBuf, String> {
	let mut Out:BTreeMap<PathBuf, String> = BTreeMap::new();

	match Element {
		"all" | "All" => {
			if let Ok(Entries) = std::fs::read_dir(Root.join("Element")) {
				for Each in Entries.flatten() {
					Snapshot_Dir(&Each.path().join("Model"), &mut Out);
				}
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
fn Snapshot_Dir(Model:&Path, Out:&mut BTreeMap<PathBuf, String>) {
	let Ok(Entries) = std::fs::read_dir(Model) else {
		return;
	};

	for Each in Entries.flatten() {
		let At = Each.path();

		if At.extension().and_then(|Each| Each.to_str()) != Some("md") {
			continue;
		}

		if let Ok(Text) = std::fs::read_to_string(&At) {
			let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

			Out.insert(Key, Store::Model::Digest_Of(&Text));
		}
	}
}
