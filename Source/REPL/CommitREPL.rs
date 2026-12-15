//! # REPL::CommitREPL: dev-only auto-commit of the projections a `project` run wrote
//!
//! ## What this is
//!
//! A REPL-only observer, off by default. While it is on, the files a
//! `project` run wrote are committed in the repository that owns them with
//! `git2` - one static commit per repository, authored `Store
//! <Store@Editor.Land>`, carrying only the projection files whose bytes
//! changed. It never pushes, never touches a file the run did not write, and
//! never sweeps the rest of the work tree or the index into the commit.
//!
//! ## Why it exists
//!
//! A projection is a pure function of the store (`Change::Read` ->
//! `Model::Changes`), so a development session that regenerates it can record
//! the result as its own commit without the agent running `git add . ; git
//! commit`. The mode is for research development only: it is toggled from the
//! REPL (`commit on` / `commit off`) and is absent from every product path.
//!
//! ## What it refuses
//!
//! - A commit with no change: a projection whose bytes equal HEAD's tree is
//!   skipped, and a repository with nothing changed produces no commit.
//! - A file outside a repository: skipped, never staged.
//! - A sweep of the work tree: only the named projection paths enter the commit
//!   tree; whatever else is staged or modified is left alone.
//! - A push: the commit is local and static (fixed identity and time), so the
//!   same parent, tree and message produce the same commit id.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

/// The fixed identity: the commit is written by the store's projection
/// observer, never by a person.
const Identity:&str = "Store";

/// The fixed address beside the identity.
const Address:&str = "Store@Editor.Land";

/// The REPL's CommitREPL toggle.
#[derive(Debug, Default)]
pub struct State {
	pub Enabled:bool,
}

/// Turn the observer on for this REPL session.
pub fn Enable(State:&mut State) { State.Enabled = true; }

/// Turn the observer off.
pub fn Disable(State:&mut State) { State.Enabled = false; }

/// Commit the projection files one `project` run wrote, grouped by the
/// repository that owns each file.
pub fn Files(Files:&[PathBuf], Message:&str) -> Result<Vec<String>, String> {
	let mut By_Repo:BTreeMap<
		PathBuf,
		(crate::Repository::Struct, Vec<PathBuf>),
	> = BTreeMap::new();

	for At in Files {
		let Some(Parent) = At.parent() else {
			continue;
		};

		let Target = match crate::Repository::Open::Fn(Parent) {
			Ok(Each) => Each,

			Err(_) => {
				continue;
			},
		};

		By_Repo
			.entry(Target.Path.clone())
			.or_insert_with(|| (Target.clone(), Vec::new()))
			.1
			.push(At.clone());
	}

	let mut Out:Vec<String> = Vec::new();

	for (_, (Target, Paths)) in By_Repo {
		match Commit(&Target, &Paths, Message)? {
			Some(Oid) => {
				Out.push(format!(
					"commitrepl: committed {} in {} ({} file(s))",
					crate::Repository::Short::Fn(Oid),
					Target.Path.display(),
					Paths.len()
				));
			},

			None => {
				Out.push(format!(
					"commitrepl: nothing changed in {}",
					Target.Path.display()
				));
			},
		}
	}

	Ok(Out)
}

/// Commit `Paths` (absolute, inside `Target`) as one commit on the current
/// branch; `None` when the resulting tree equals HEAD's tree.
pub fn Commit(
	Target:&crate::Repository::Struct,

	Paths:&[PathBuf],

	Message:&str,
) -> Result<Option<git2::Oid>, String> {
	let Handle = crate::Repository::Handle::Fn(Target)
		.map_err(|Each| format!("{Each}"))?;

	let Root =
		Target.Path.canonicalize().unwrap_or_else(|_| Target.Path.clone());

	let mut Index =
		Handle.index().map_err(|Each| format!("git: index: {Each}"))?;

	let Head_Tree =
		Handle.head().ok().and_then(|Each| Each.peel_to_tree().ok());

	let mut Changed:Vec<git2::IndexEntry> = Vec::new();

	for At in Paths {
		let Canonical = At.canonicalize().unwrap_or_else(|_| At.clone());

		let Ok(Relative) = Canonical.strip_prefix(&Root) else {
			continue;
		};

		if !Canonical.is_file() {
			continue;
		}

		Index.add_path(Relative).map_err(|Each| {
			format!("git: add {}: {Each}", Relative.display())
		})?;

		if let Some(Entry) = Index.get_path(Relative, 0) {
			Changed.push(Entry);
		}
	}

	if Changed.is_empty() {
		return Ok(None);
	}

	// Build the commit tree from HEAD plus only these entries, in a copy of
	// the index, so nothing else staged or modified enters the commit.
	let Source = Index
		.path()
		.ok_or_else(|| String::from("git: the index has no path"))?;

	let Copy = std::env::temp_dir()
		.join(format!("maintain-commitrepl-{}.index", std::process::id()));

	std::fs::copy(Source, &Copy)
		.map_err(|Each| format!("git: copy index: {Each}"))?;

	let Built = {
		let mut Temp = git2::Index::open(&Copy)
			.map_err(|Each| format!("git: open index copy: {Each}"))?;

		match &Head_Tree {
			Some(Tree) => {
				Temp.read_tree(Tree)
					.map_err(|Each| format!("git: read-tree: {Each}"))?;
			},

			None => {
				Temp.clear().map_err(|Each| format!("git: clear: {Each}"))?;
			},
		}

		for Entry in &Changed {
			Temp.add(Entry)
				.map_err(|Each| format!("git: add entry: {Each}"))?;
		}

		Temp.write_tree_to(&Handle)
			.map_err(|Each| format!("git: write-tree: {Each}"))
	};

	let _ = std::fs::remove_file(&Copy);

	let Tree = Built?;

	// The commit tree was built from a copy of the index; write the real index
	// so the committed paths' entries match the new HEAD. Without this the
	// on-disk index keeps the pre-commit entries and `git status` reports the
	// committed files as staged.
	Index
		.write()
		.map_err(|Each| format!("git: write index: {Each}"))?;

	if Head_Tree.as_ref().map(|Each| Each.id()) == Some(Tree) {
		return Ok(None);
	}

	let Object = Handle
		.find_tree(Tree)
		.map_err(|Each| format!("git: tree {Tree}: {Each}"))?;

	// Static: fixed identity and time, so the same parent, tree and message
	// always produce the same commit id.
	let Time = git2::Time::new(0, 0);

	let Signature = git2::Signature::new(Identity, Address, &Time)
		.map_err(|Each| format!("git: signature: {Each}"))?;

	let (Parent, Ref_Name) = match Handle.head() {
		Ok(Current) => {
			let Parent = Current.peel_to_commit().ok();

			let Ref = Current
				.name()
				.map_err(|Each| format!("git: head name: {Each}"))?
				.to_string();

			(Parent, Ref)
		},

		Err(_) => {
			let Symbolic = Handle
				.find_reference("HEAD")
				.map_err(|Each| format!("git: HEAD: {Each}"))?;

			let Ref = Symbolic
				.symbolic_target()
				.map_err(|Each| format!("git: HEAD: {Each}"))?
				.ok_or_else(|| String::from("git: HEAD is not symbolic"))?
				.to_string();

			(None, Ref)
		},
	};

	let Parents:Vec<&git2::Commit> = Parent.iter().collect();

	let Oid = Handle
		.commit(None, &Signature, &Signature, Message, &Object, &Parents)
		.map_err(|Each| format!("git: commit: {Each}"))?;

	Handle
		.reference(&Ref_Name, Oid, true, "CommitREPL")
		.map_err(|Each| format!("git: move {Ref_Name}: {Each}"))?;

	Ok(Some(Oid))
}
