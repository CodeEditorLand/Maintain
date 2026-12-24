//! # Console::Condense: one deliberate pass - regenerate and record (internal)
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Predicate) -> Result<(), String>`: runs
//! `Store::Build::Projector::Fn` for `Element` and appends a `Store::Knowledge::Change::Type` row
//! for every returned file under the Land root whose digest differs from
//! the snapshot taken before the run.
//! - `MUST` write no `Change` row for an unchanged file (mechanism: the
//! `Before` digest comparison in `Fn`).
//! - Refuses a failed projection or row write with `Err(String)`
//! (mechanism: `Result` and `?`).
//!
//! ## Limits
//!
//! - Does not scan the work tree: `Snapshot` digests only `Model/*.md`
//! files under the target before the run, and only files the projector
//! returns are compared.
//! - Does not expose a Console command; condensing is an internal pass.

mod Snapshot;

mod Snapshot_Dir;

/// Regenerate `Element`'s projections, record the changed ones.
///
/// # Errors
///
/// Returns `Err` when the Land root cannot be resolved, the projector fails
/// or a `Change` row cannot be written.
pub fn Fn(Store:&Path, Element:&str, Predicate:&str) -> Result<(), String> {
	let Root = M!(crate::Runtime::Root::Fn::Fn() |> Text)?;

	let Dir = match Element {
		"Store" => Root.join("Substrate").join("Store"),

		"all" | "All" => Root.clone(),

		Other => Root.join("Element").join(Other),
	};

	let Root = Root.canonicalize().unwrap_or(Root);

	let Before = crate::Console::Condense::Snapshot::Fn(&Dir, Element, &Root);

	let Files = Store::Build::Projector::Fn(Store, Element, &Dir)?;

	let mut Changed:Vec<(PathBuf, String)> = Vec::new();

	for At in &Files {
		let Key = At.canonicalize().unwrap_or_else(|_| At.clone());

		let Text = M!(Take_Ok_Or(
			std::fs::read_to_string(&Key),
			Each,
			_,
			continue
		));

		match Before.get(&Key) {
			Some(Was) => {
				if *Was == Projective::File::Digest_Of::Fn(&Text) {
					continue;
				}
			},

			None => {},
		}

		let Was = Before
			.get(&Key)
			.cloned()
			.unwrap_or_else(|| String::from("absent"));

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

		Store::Knowledge::Change::Landed::Fn(
			Store,
			&Root,
			&Relative,
			Was,
			Predicate,
			"Projective::File::Gate",
			"landed",
			&At_Date,
		)?;

		Rows += 1;
	}

	println!("condense {Element}: {Rows} change row(s)");

	Ok(())
}

use std::path::{Path, PathBuf};
