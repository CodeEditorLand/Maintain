//! # Format::Exclusion::Validate: descriptor invariants before any mirror projection
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: refuses an empty rule name, a duplicate rule
//!   name, a rule with no projection at all, an empty or multi-line pattern in
//!   any projection, a duplicate `.prettierignore` pattern, `rustfmt.toml`
//!   entry, `files.watcherExclude` key, `files.exclude` or `search.exclude`
//!   key, `formatFiles.excludedFolders` entry or Format walk prune name, a
//!   duplicate walk suffix or vendored rule, and a group whose title is empty,
//!   whose comment prose is empty, or whose comment prose does not open with
//!   its title.
//! - `MUST` run before every projection (`Project::Fn` calls it first) so an
//!   inconsistent descriptor is refused instead of overwriting the mirrors.
//!
//! ## Limits
//!
//! - Pure descriptor invariants only; it does not read the filesystem or the
//!   mirror files.

/// Validate the one authored exclusion descriptor.
///
/// # Errors
///
/// Returns the first violated descriptor invariant as a message.
pub fn Fn() -> Result<(), String> { Check(super::Source::Rules()) }

/// Validate one group's title and comment prose pair.
///
/// # Errors
///
/// Returns `Err` when the title is empty, the comment prose is empty, or the
/// comment prose does not open with the title line.
pub fn Check_Prose(Title: &str, Comment: &str) -> Result<(), String> {
	if Title.trim().is_empty() {
		return Err(String::from("exclusion descriptor: group title is empty"));
	}

	if Comment.trim().is_empty() {
		return Err(format!(
			"exclusion descriptor: group `{Title}` has no comment prose"
		));
	}

	if Comment.split('\n').next().unwrap_or("") != Title {
		return Err(format!(
			"exclusion descriptor: group `{Title}` comment prose does not open with its title"
		));
	}

	Ok(())
}

/// Validate one exclusion descriptor rule slice. The authored source is the
/// only production caller; negative controls pass mutated slices.
///
/// # Errors
///
/// Returns the first violated descriptor invariant as a message.
pub fn Check(Rules: &[super::Model::Rule]) -> Result<(), String> {
	let mut Names: BBTreeSet<&str> = BBTreeSet::new();

	let mut Prettier: BBTreeSet<&str> = BBTreeSet::new();

	let mut Rustfmt: BBTreeSet<&str> = BBTreeSet::new();

	let mut Files: BBTreeSet<&str> = BBTreeSet::new();

	let mut Watcher: BBTreeSet<&str> = BBTreeSet::new();

	let mut Search: BBTreeSet<&str> = BBTreeSet::new();

	let mut Folders: BBTreeSet<&str> = BBTreeSet::new();

	let mut Prune: BBTreeSet<&str> = BBTreeSet::new();

	let mut Suffixes: BBTreeSet<String> = BBTreeSet::new();

	let mut Vendored = 0usize;

	for Rule in Rules {
		if Rule.Name.is_empty() || !Names.insert(Rule.Name) {
			return Err(format!(
				"exclusion descriptor: rule `{}` is empty or duplicated",
				Rule.Name
			));
		}

		let Has_Projection = !Rule.Prettier.is_empty()
			|| !Rule.Rustfmt.is_empty()
			|| !Rule.Files_Exclude.is_empty()
			|| !Rule.Watcher_Exclude.is_empty()
			|| !Rule.Search_Exclude.is_empty()
			|| !Rule.Format_Files.is_empty()
			|| !Rule.Excluded_Folder.is_empty()
			|| !Rule.Prune.is_empty()
			|| !Rule.Suffix.is_empty()
			|| Rule.Vendored;

		if !Has_Projection {
			return Err(format!(
				"exclusion descriptor: rule `{}` projects nothing",
				Rule.Name
			));
		}

		for Pattern in Rule.Prettier {
			if Pattern.trim().is_empty() || Pattern.contains('\n') {
				return Err(format!(
					"exclusion descriptor: rule `{}` has an empty or multi-line prettier pattern",
					Rule.Name
				));
			}

			if !Prettier.insert(*Pattern) {
				return Err(format!(
					"exclusion descriptor: prettier pattern `{Pattern}` is declared twice"
				));
			}
		}

		for Entry in Rule.Rustfmt {
			if Entry.trim().is_empty() || Entry.contains('\n') {
				return Err(format!(
					"exclusion descriptor: rule `{}` has an empty or multi-line rustfmt entry",
					Rule.Name
				));
			}

			if !Rustfmt.insert(*Entry) {
				return Err(format!(
					"exclusion descriptor: rustfmt entry `{Entry}` is declared twice"
				));
			}
		}

		for (Key, _) in Rule.Files_Exclude {
			if Key.trim().is_empty() || !Files.insert(*Key) {
				return Err(format!(
					"exclusion descriptor: files.exclude key `{Key}` is empty or duplicated"
				));
			}
		}

		for Key in Rule.Watcher_Exclude {
			if Key.trim().is_empty() || !Watcher.insert(*Key) {
				return Err(format!(
					"exclusion descriptor: watcher key `{Key}` is empty or duplicated"
				));
			}
		}

		for (Key, _) in Rule.Search_Exclude {
			if Key.trim().is_empty() || !Search.insert(*Key) {
				return Err(format!(
					"exclusion descriptor: search key `{Key}` is empty or duplicated"
				));
			}
		}

		for Key in Rule.Format_Files {
			if Key.trim().is_empty() || Key.contains(',') || Key.contains('\n')
			{
				return Err(format!(
					"exclusion descriptor: rule `{}` has an invalid formatFiles fragment",
					Rule.Name
				));
			}
		}

		for Folder in Rule.Excluded_Folder {
			if Folder.trim().is_empty() || !Folders.insert(*Folder) {
				return Err(format!(
					"exclusion descriptor: excluded folder `{Folder}` is empty or duplicated"
				));
			}
		}

		for Name in Rule.Prune {
			if Name.trim().is_empty() || !Prune.insert(*Name) {
				return Err(format!(
					"exclusion descriptor: prune name `{Name}` is empty or duplicated"
				));
			}
		}

		for Parts in Rule.Suffix {
			if Parts.is_empty() || Parts.iter().any(|Each| Each.is_empty()) {
				return Err(format!(
					"exclusion descriptor: rule `{}` has an empty suffix segment",
					Rule.Name
				));
			}

			if !Suffixes.insert(Parts.join("/")) {
				return Err(format!(
					"exclusion descriptor: rule `{}` repeats a walk suffix",
					Rule.Name
				));
			}
		}

		if Rule.Vendored {
			Vendored += 1;
		}
	}

	if Vendored != 1 {
		return Err(format!(
			"exclusion descriptor: expected one vendored fork rule, found {Vendored}"
		));
	}

	for Group in super::Model::Group::All {
		Check_Prose(Group.Title(), Group.Comment())?;
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;
