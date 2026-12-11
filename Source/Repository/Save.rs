//! # Repository::Save: commit, push and pull every repository of the tree
//!
//! ## What this is
//!
//! The `Save` operation: the staged paths of one repository, committed one
//! directory at a time from a tree built beside the real index, then pushed
//! and fast-forwarded - every step through `git2`, with no process spawned.
//!
//! ## Why it exists
//!
//! A save has to commit exactly what the author staged, and a partially
//! staged file is the case that decides how: the work tree may hold content
//! the index does not, so a commit built by re-hashing the work tree commits
//! the wrong bytes. Building each commit's tree from the real index's own
//! entries keeps them, and building it in a *copy* of that index means the
//! author's index is never moved, emptied or rewritten by the sweep.
//!
//! One commit per directory, deepest first, is the shape the previous
//! implementation settled on: one commit for a whole tree turns every change
//! into an unreadable log, and a directory is the smallest unit whose message
//! can be true.
//!
//! ## What it refuses
//!
//! - A subprocess: `git add`, `git commit`, `git push` and `git pull` are four
//!   programs and four output formats to parse; `git2` answers all four.
//! - A second index: the tree is built in a copy of the real index under the
//!   system temporary directory, and the copy is removed before returning, so a
//!   failed save cannot leave the author's index replaced by a sparse one.
//! - A conflicted commit: a repository with an unresolved merge is reported and
//!   left alone, because committing one side of a conflict is a decision no
//!   sweep may make.
//! - A force: the pull is a fast-forward or it is reported; a diverged branch
//!   is not rebased, and the work tree is checked out safely so unstaged work
//!   is never overwritten.
//! - An unstaged path: only paths the index reports as staged are committed, so
//!   a sweep never sweeps up work in progress.
//!
//! ## Why the helpers stay
//!
//! This verb is one mechanism, not a set of atoms: `One` opens the
//! repository, reads the staged paths, groups them, builds each sparse tree
//! from the real index, commits it, then pushes and pulls. `Sparse` calls
//! `TreeOf`, which calls `HeadTree`; `Groups` calls `Depth`; `Message` calls
//! `Label`. Splitting them into one-definition files would move the
//! mechanism's private state across module boundaries without making any of
//! them independently addressable, so the house style keeps them here and
//! documents the exception.

use std::{collections::BTreeMap, env, fs, path::Path};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// Save every repository of the tree.
pub fn Fn(LandRoot:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(LandRoot, Whole)?;

	Report::Line(
		Word::Save,
		&["repositories", &Tree.len().to_string(), "git2", "sparse"],
	);

	let mut Saved = 0usize;

	for Target in &Tree {
		Report::Detail(Word::Repository, &[&Target.Path.display().to_string()]);

		One(Target, DryRun)?;

		Saved += 1;
	}

	Report::Detail(Word::Done, &[&Saved.to_string(), "processed"]);

	Ok(())
}

/// Commit the gitlinks this repository's index moved, and push the branch.
pub(crate) fn Pinned(Target:&crate::Repository::Struct) -> Type<String> {
	let Handle = Open(Target)?;

	let Paths = Changed(&Handle)?;

	let Oid = match Paths.is_empty() {
		true => None,

		false => {
			let Tree = Sparse(&Handle, &Paths, 0)?;

			let Message = format!(
				"pin({}): {} submodule(s)\n\n{}",
				Target.Name,
				Paths.len(),
				Paths
					.iter()
					.map(|Each| format!("- {}", Each))
					.collect::<Vec<_>>()
					.join("\n")
			);

			Some(Commit(&Handle, Tree, &Message)?)
		},
	};

	let Pushed = match Upstream(&Handle) {
		Some((Remote, Branch)) => {
			Push(&Handle, &Remote, &Branch);

			format!("pushed {}/{}", Remote, Branch)
		},

		None => match Current(&Handle) {
			Some(Branch) => match Handle.find_remote("Source").is_ok() {
				true => {
					Push(&Handle, "Source", &Branch);

					format!("pushed Source/{}", Branch)
				},

				false => {
					Report::Detail(
						Word::Skip,
						&["no upstream and no Source - not pushed"],
					);

					"not pushed".to_string()
				},
			},

			None => {
				Report::Detail(Word::Skip, &["detached HEAD - not pushed"]);

				"not pushed".to_string()
			},
		},
	};

	let Committed = match Oid {
		Some(Oid) => {
			format!(
				"committed {} ({} submodule(s)), ",
				Short(Oid),
				Paths.len()
			)
		},

		None => "no pinned gitlink, ".to_string(),
	};

	Ok(format!("{}{}", Committed, Pushed))
}

/// The branch HEAD points at, when it points at one.
fn Current(Handle:&git2::Repository) -> Option<String> {
	Handle
		.head()
		.ok()?
		.shorthand()
		.ok()
		.map(str::to_string)
}

/// The gitlink paths whose index entry differs from HEAD's tree.
fn Changed(Handle:&git2::Repository) -> Type<Vec<String>> {
	let Head = Handle.head().ok().and_then(|Each| Each.peel_to_tree().ok());

	let Index = Handle
		.index()
		.map_err(|Cause| Enum::Git(format!("index: {}", Cause)))?;

	let mut Paths = Vec::new();

	for Each in Index.iter() {
		if Each.mode != 0o160000 {
			continue;
		}

		let Path = String::from_utf8_lossy(&Each.path).into_owned();

		let Old = match &Head {
			Some(Tree) => {
				Tree.get_path(Path::new(&Path)).ok().map(|Entry| Entry.id())
			},

			None => None,
		};

		if Old != Some(Each.id) {
			Paths.push(Path);
		}
	}

	Ok(Paths)
}

/// Save one repository: one commit per directory, then push, then pull.
fn One(Target:&crate::Repository::Struct, DryRun:bool) -> Type<()> {
	let Handle = Open(Target)?;

	let Conflicted =
		Handle.index().map(|Index| Index.has_conflicts()).unwrap_or(false);

	if Conflicted {
		Report::Warn(
			&Target.Path.display().to_string(),
			Word::Skip,
			"unresolved conflict - left alone",
		);

		return Ok(());
	}

	let Staged = Staged(&Handle, Target)?;

	if Staged.is_empty() {
		Report::Detail(Word::Skip, &["nothing staged"]);

		return Ok(());
	}

	for (Group, (Directory, Files)) in Groups(&Staged).iter().enumerate() {
		if DryRun {
			Report::Detail(
				Word::Plan,
				&[Label(Directory), &Files.len().to_string()],
			);

			continue;
		}

		let Tree = Sparse(&Handle, Files, Group)?;

		let Oid = Commit(&Handle, Tree, &Message(Directory, Files))?;

		Report::Detail(
			Word::Commit,
			&[Label(Directory), &Short(Oid), &Files.len().to_string()],
		);
	}

	if DryRun {
		return Ok(());
	}

	match Upstream(&Handle) {
		Some((Remote, Branch)) => {
			Push(&Handle, &Remote, &Branch);

			Pull(&Handle, &Remote, &Branch);
		},

		None => {
			Report::Detail(Word::Skip, &["no upstream - not pushed"]);
		},
	}

	Ok(())
}

/// Open the repository one work tree names.
fn Open(Target:&crate::Repository::Struct) -> Type<git2::Repository> {
	git2::Repository::open(&Target.Path).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Target.Path.display(), Cause))
	})
}

/// Every path the index reports as staged, sorted and deduplicated.
fn Staged(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,
) -> Type<Vec<String>> {
	let mut Options = git2::StatusOptions::new();

	Options
		.include_untracked(false)
		.include_ignored(false)
		.recurse_untracked_dirs(false);

	let Listed = Handle.statuses(Some(&mut Options)).map_err(|Cause| {
		Enum::Git(format!("status {}: {}", Target.Path.display(), Cause))
	})?;

	let Staged = git2::Status::INDEX_NEW
		| git2::Status::INDEX_MODIFIED
		| git2::Status::INDEX_DELETED
		| git2::Status::INDEX_RENAMED
		| git2::Status::INDEX_TYPECHANGE;

	let mut Paths:Vec<String> = Listed
		.iter()
		.filter(|Each| Each.status().intersects(Staged))
		.filter_map(|Each| Each.path().ok().map(|At| At.to_string()))
		.collect();

	Paths.sort();

	Paths.dedup();

	Ok(Paths)
}

/// The staged paths, grouped by directory, deepest first.
fn Groups(Staged:&[String]) -> Vec<(String, Vec<String>)> {
	let mut Map:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Each in Staged {
		let Directory = match Path::new(Each).parent() {
			Some(Parent) => Parent.to_string_lossy().into_owned(),

			None => String::new(),
		};

		Map.entry(Directory).or_default().push(Each.clone());
	}

	let mut Groups:Vec<(String, Vec<String>)> = Map.into_iter().collect();

	Groups.sort_by(|Left, Right| {
		Depth(&Right.0).cmp(&Depth(&Left.0)).then_with(|| Left.0.cmp(&Right.0))
	});

	Groups
}

/// How deep a directory sits, for the deepest-first order.
fn Depth(Directory:&str) -> usize {
	match Directory.is_empty() {
		true => 0,

		false => Directory.matches('/').count() + 1,
	}
}

/// Build the tree one commit carries: HEAD, with only this group's entries.
///
/// The index is copied, not borrowed: `read_tree` replaces the copy's contents
/// with HEAD's, the group's entries are replayed from the real index byte for
/// byte (mode, object and stage included), and a path the real index does not
/// hold is a deletion. The copy is removed before returning.
fn Sparse(
	Handle:&git2::Repository,

	Files:&[String],

	Group:usize,
) -> Type<git2::Oid> {
	let Head = HeadTree(Handle).ok();

	let Real = Handle
		.index()
		.map_err(|Cause| Enum::Git(format!("index: {}", Cause)))?;

	let Source = Real
		.path()
		.ok_or_else(|| Enum::Git("the index has no path".to_string()))?;

	let Copy = env::temp_dir().join(format!(
		"maintain-save-{}-{}.index",
		std::process::id(),
		Group
	));

	fs::copy(Source, &Copy).map_err(Enum::IO)?;

	let Written = TreeOf(&Copy, &Real, Head.as_ref(), Files, Handle);

	let _ = fs::remove_file(&Copy);

	Written
}

/// The body of the tree build, so the copy is removed on every path.
///
/// `Head` is `None` for a repository with no commits yet: the copy is cleared
/// instead of filled from a tree that does not exist, so the first save of a
/// fresh repository commits exactly its staged entries.
fn TreeOf(
	Copy:&Path,

	Real:&git2::Index,

	Head:Option<&git2::Tree<'_>>,

	Files:&[String],

	Handle:&git2::Repository,
) -> Type<git2::Oid> {
	let mut Temp = git2::Index::open(Copy).map_err(|Cause| {
		Enum::Git(format!("open {}: {}", Copy.display(), Cause))
	})?;

	match Head {
		Some(Found) => {
			Temp.read_tree(Found)
				.map_err(|Cause| Enum::Git(format!("read-tree: {}", Cause)))?;
		},

		None => {
			Temp.clear()
				.map_err(|Cause| Enum::Git(format!("clear: {}", Cause)))?;
		},
	}

	for Each in Files {
		let At = Path::new(Each);

		match Real.get_path(At, 0) {
			Some(Entry) => {
				Temp.add(&Entry).map_err(|Cause| {
					Enum::Git(format!("add {}: {}", At.display(), Cause))
				})?;
			},

			None => {
				let _ = Temp.remove_path(At);
			},
		}
	}

	Temp.write_tree_to(Handle)
		.map_err(|Cause| Enum::Git(format!("write-tree: {}", Cause)))
}

/// The commit one group's tree becomes, and the move of the branch over it.
fn Commit(
	Handle:&git2::Repository,

	Tree:git2::Oid,

	Message:&str,
) -> Type<git2::Oid> {
	let Object = Handle
		.find_tree(Tree)
		.map_err(|Cause| Enum::Git(format!("tree {}: {}", Tree, Cause)))?;

	let Signature = Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		.map_err(|Cause| Enum::Git(format!("signature: {}", Cause)))?;

	let (Parent, Name) = match Handle.head() {
		Ok(Current) => {
			let Parent = Current.peel_to_commit().ok();

			let Name = Current
				.name()
				.map_err(|Cause| Enum::Git(format!("head name: {}", Cause)))?
				.to_string();

			(Parent, Name)
		},

		// An unborn HEAD is a repository with no commits yet: the branch to
		// create is the one HEAD points at, and the commit has no parent.
		Err(_) => {
			let Symbolic = Handle
				.find_reference("HEAD")
				.map_err(|Cause| Enum::Git(format!("HEAD: {}", Cause)))?;

			let Name = Symbolic
				.symbolic_target()
				.map_err(|Cause| Enum::Git(format!("HEAD: {}", Cause)))?
				.ok_or_else(|| Enum::Git("HEAD is not symbolic".to_string()))?
				.to_string();

			(None, Name)
		},
	};

	let Parents:Vec<&git2::Commit> = Parent.iter().collect();

	let Oid = Handle
		.commit(None, &Signature, &Signature, Message, &Object, &Parents)
		.map_err(|Cause| Enum::Git(format!("commit: {}", Cause)))?;

	Handle
		.reference(&Name, Oid, true, "Save")
		.map_err(|Cause| Enum::Git(format!("move {}: {}", Name, Cause)))?;

	Ok(Oid)
}

/// The remote and branch this repository's HEAD tracks.
fn Upstream(Handle:&git2::Repository) -> Option<(String, String)> {
	let Head = Handle.head().ok()?;

	let Branch = git2::Branch::wrap(Head);

	let Upstream = Branch.upstream().ok()?;

	let Name = Upstream.name().ok()??;

	let Rest = Name.strip_prefix("refs/remotes/")?;

	let (Remote, Branch) = Rest.split_once('/')?;

	Some((Remote.to_string(), Branch.to_string()))
}

/// Push the current branch to its upstream branch, reporting a refusal.
fn Push(Handle:&git2::Repository, Remote:&str, Branch:&str) {
	let Local = Handle
		.head()
		.ok()
		.and_then(|Each| Each.shorthand().ok().map(|Name| Name.to_string()))
		.unwrap_or_else(|| "HEAD".to_string());

	let RefSpec = format!("refs/heads/{}:refs/heads/{}", Local, Branch);

	let Pushed = match Handle.find_remote(Remote) {
		Ok(mut Found) => {
			let mut Options = git2::PushOptions::new();

			Options.remote_callbacks(crate::Repository::Credentials::Fn());

			Found
				.push(&[&RefSpec], Some(&mut Options))
				.map_err(|Cause| format!("push {}: {}", Remote, Cause))
		},

		Err(Cause) => Err(format!("remote {}: {}", Remote, Cause)),
	};

	match Pushed {
		Ok(()) => {
			Report::Detail(Word::Upstream, &[Remote, Branch, "pushed"]);
		},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&Cause,
			);
		},
	}
}

/// Fetch the upstream and fast-forward to it, or report why not.
fn Pull(Handle:&git2::Repository, Remote:&str, Branch:&str) {
	let Fetched = match Handle.find_remote(Remote) {
		Ok(mut Found) => {
			let mut Options = git2::FetchOptions::new();

			Options.remote_callbacks(crate::Repository::Credentials::Fn());

			Found
				.fetch(&[Branch], Some(&mut Options), None)
				.map_err(|Cause| format!("fetch {}: {}", Remote, Cause))
		},

		Err(Cause) => Err(format!("remote {}: {}", Remote, Cause)),
	};

	match Fetched {
		Ok(()) => {},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&Cause,
			);

			return;
		},
	}

	let Tracked = format!("refs/remotes/{}/{}", Remote, Branch);

	let Wanted = match Handle.refname_to_id(&Tracked) {
		Ok(Found) => Found,

		Err(_) => return,
	};

	let Current = match Handle.head() {
		Ok(Found) => Found,

		Err(_) => return,
	};

	let Head = match Current.peel_to_commit() {
		Ok(Found) => Found,

		Err(_) => return,
	};

	if Wanted == Head.id() {
		Report::Detail(Word::Upstream, &[Remote, Branch, "current"]);

		return;
	}

	if !Handle.graph_descendant_of(Wanted, Head.id()).unwrap_or(false) {
		Report::Warn(
			&Handle.path().display().to_string(),
			Word::Behind,
			"diverged from upstream - left alone",
		);

		return;
	}

	let Name = match Current.name() {
		Ok(Found) => Found.to_string(),

		Err(_) => return,
	};

	match Handle.reference(&Name, Wanted, true, "Save") {
		Ok(_) => {},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("fast-forward {}: {}", Name, Cause),
			);

			return;
		},
	}

	let mut Options = git2::build::CheckoutBuilder::new();

	Options.safe();

	match Handle.checkout_head(Some(&mut Options)) {
		Ok(()) => {
			Report::Detail(Word::Upstream, &[Remote, Branch, "fast-forwarded"]);
		},

		Err(Cause) => {
			Report::Warn(
				&Handle.path().display().to_string(),
				Word::Upstream,
				&format!("checkout: {} - branch moved, work tree not", Cause),
			);
		},
	}
}

/// The message one group's commit carries.
fn Message(Directory:&str, Files:&[String]) -> String {
	let mut Out =
		format!("save({}): {} file(s)", Label(Directory), Files.len());

	for Each in Files {
		Out.push_str("\n\n- ");

		Out.push_str(Each);
	}

	Out
}

/// The directory a commit names, or the repository root.
fn Label(Directory:&str) -> &str {
	match Directory.is_empty() {
		true => "(repository root)",

		false => Directory,
	}
}

/// The first seven characters of an object id.
fn Short(Oid:git2::Oid) -> String {
	let Text = Oid.to_string();

	Text[..7.min(Text.len())].to_string()
}

/// The tree of the repository's HEAD commit.
fn HeadTree(Handle:&git2::Repository) -> Type<git2::Tree<'_>> {
	Handle
		.head()
		.ok()
		.and_then(|Each| Each.peel_to_tree().ok())
		.ok_or_else(|| Enum::Git("HEAD has no tree".to_string()))
}
