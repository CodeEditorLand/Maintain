//! # Repository::Gitlink::Sync::Absorb: move an embedded `.git` into `.git/modules`
//!
//! ## Contract
//!
//! - `Fn(Target, DryRun) -> Type<String>`: for every initialised submodule
//!   whose `.git` is a directory, moves it into `<parent git
//!   dir>/modules/<name>`, writes a relative `gitdir:` pointer in its place,
//!   sets `core.worktree` to the relative path back, and returns a summary
//!   line.
//! - `MUST` move the store before writing the pointer, and write both pointers
//!   relative (mechanism: `fs::rename` before `fs::write`; `Relative::Fn`).
//! - `MUST NOT` spawn `git` (mechanism: `fs` and `git2::Config` only).
//! - `MUST NOT` write when `DryRun` is true (mechanism: `if DryRun { continue;
//!   }`).
//! - Refuses a submodule whose module store already exists: counted as refused
//!   and left alone (mechanism: `Store.exists()` match).
//! - Counts a submodule whose `.git` is not a directory as already absorbed
//!   (mechanism: `!Embedded.is_dir()`).
//!
//! ## Limits
//!
//! - Does not roll back a move if writing the pointer or config fails.
//! - Does not remove an existing module store or merge two stores.
//! - Does not recurse beyond the initialised submodules `Submodules::Fn`
//!   reports.
//!
//! Because: libgit2 has no `absorbgitdirs` call, but the operation is only a
//! directory move, one pointer line and one config key.
//!
//! Cohesive mechanism: `Fn` and the inline `Relative` module form one absorb
//! operation; the relative-path calculation exists only for its two pointers.

pub mod Relative {
	//! # Repository::Gitlink::Sync::Absorb::Relative: the path from one directory to another
	//!
	//! ## Contract
	//!
	//! - `Fn(From, To) -> PathBuf`: the relative path from `From` to `To`, both
	//!   absolute and canonical.
	//! - `MUST` compare components only; the caller already holds canonical
	//!   paths (mechanism: `components`).
	//!
	//! ## Limits
	//!
	//! - Does not canonicalise either path.
	//! - Does not check that the result resolves to `To`.

	/// The path from one directory to another, both absolute.
	pub fn Fn(From: &Path, To: &Path) -> PathBuf {
		let Left: Vec<_> = From.components().collect();

		let Right: Vec<_> = To.components().collect();

		let Common = Left
			.iter()
			.zip(Right.iter())
			.take_while(|(One, Other)| One == Other)
			.count();

		let mut Out = PathBuf::new();

		for _ in Common..Left.len() {
			Out.push("..");
		}

		for Each in &Right[Common..] {
			Out.push(Each);
		}

		Out
	}

	use std::path::{Path, PathBuf};
}

/// Absorb the submodule git directories of `Target`.
///
/// # Errors
///
/// Returns `Enum::IO` when a directory move or pointer write fails, `Enum::Git`
/// when the store config cannot be opened or written, and an error from
/// `Submodules::Fn` or `Handle::Fn`.
pub fn Fn(
	Target: &crate::RepositoryRepository,

	DryRun: bool,
) -> ErrorResultType<String> {
	let Declared = crate::Gitlink::Declare::Submodules::Fn(Target)?;

	let Handle = crate::Read::Locate::Handle::Fn(Target)?;

	let mut Absorbed = 0usize;

	let mut Already = 0usize;

	let mut Refused = 0usize;

	for Each in Declared.iter().filter(|Each| Each.Initialised) {
		let Work = Target.Path.join(&Each.Path);

		let Embedded = Work.join(".git");

		if !Embedded.is_dir() {
			Already += 1;

			continue;
		}

		let Store = Handle.path().join("modules").join(&Each.Name);

		if Store.exists() {
			Refused += 1;

			continue;
		}

		Absorbed += 1;

		if DryRun {
			continue;
		}

		match Store.parent() {
			Some(Above) => {
				fs::create_dir_all(Above).map_err(RuntimeErrorEnum::IO)?;
			},

			None => {},
		}

		fs::rename(&Embedded, &Store).map_err(RuntimeErrorEnum::IO)?;

		// The pointer is relative, so a parent tree that is moved or cloned
		// keeps working; it is written after the move, because until the store
		// is in place there is nothing to point at.
		let Pointer = Relative::Fn(&Work, &Store);

		fs::write(&Embedded, format!("gitdir: {}\n", Pointer.display()))
			.map_err(RuntimeErrorEnum::IO)?;

		// A moved store no longer sits inside its own work tree, so the path
		// back has to be stated or every command run there reads the module
		// directory as bare.
		let mut Settings =
			git2::Config::open(&Store.join("config")).map_err(|Cause| {
				RuntimeErrorEnum::Git(format!(
					"config {}: {}",
					Store.display(),
					Cause
				))
			})?;

		Settings
			.set_str(
				"core.worktree",
				&Relative::Fn(&Store, &Work).display().to_string(),
			)
			.map_err(|Cause| {
				RuntimeErrorEnum::Git(format!("core.worktree: {}", Cause))
			})?;
	}

	Ok(match DryRun {
		true => {
			format!(
				"would absorb {} submodule git dir(s), {} already, {} refused",
				Absorbed, Already, Refused
			)
		},

		false => {
			format!(
				"absorbed {} submodule git dir(s), {} already, {} refused",
				Absorbed, Already, Refused
			)
		},
	})
}

use std::fs;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
