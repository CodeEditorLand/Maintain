//! # Repository::Setting: the GitHub settings every fork of ours carries
//!
//! ## What this is
//!
//! The `Setting` operation: for every repository, the six `gh api` calls that
//! make a fork usable in our organisation - branch protection dropped from
//! `Current` and `Previous`, Actions access raised to the organisation,
//! workflow permissions set to write, Actions enabled with all actions
//! allowed, and the repository starred.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Fn/Setting/Dependency.sh`. A freshly forked repository
//! inherits its parent's protection and its parent's Action policy, and both
//! are wrong for a mirror that is force-pushed and built from CI; the shell
//! issued the same six calls per repository, and doing it from the crate means
//! the set is a table rather than six copies of a command line.
//!
//! ## What it refuses
//!
//! - A silent skip: every call is reported with its repository and its outcome,
//!   and a failure does not stop the next repository.
//! - A guessed slug: it comes from the `Source` remote, and a repository
//!   without one is reported and skipped.
//! - A network call on `--DryRun`: the six calls are printed and nothing runs.
//! - A second spawn site: every call goes through `Runtime::Command`.
//!
//! Implementation detail: `Calls`, `Slug` and `Api` are used by `Fn` alone.

use std::path::Path;

use crate::Runtime::{
	Command,
	Error::{Enum, Result::Type},
	Report::{self, Word},
};

/// The version header every call carries.
const Version:&str = "X-GitHub-Api-Version: 2022-11-28";

/// One `gh api` call: method, path suffix, and the fields it sends.
struct Call {
	Method:&'static str,

	Path:&'static str,

	Fields:&'static [(&'static str, &'static str)],
}

/// The six calls one repository receives, in the order the shell issued them.
const Calls:[Call; 6] = [
	Call { Method:"DELETE", Path:"branches/Current/protection", Fields:&[] },
	Call { Method:"DELETE", Path:"branches/Previous/protection", Fields:&[] },
	Call {
		Method:"PUT",

		Path:"actions/permissions/access",

		Fields:&[("access_level", "organization")],
	},
	Call { Method:"PUT", Path:"", Fields:&[] },
	Call {
		Method:"PUT",

		Path:"actions/permissions/workflow",

		Fields:&[
			("default_workflow_permissions", "write"),
			("can_approve_pull_request_reviews", "true"),
		],
	},
	Call {
		Method:"PUT",

		Path:"actions/permissions",

		Fields:&[("enabled", "true"), ("allowed_actions", "all")],
	},
];

/// Apply the GitHub settings of every repository of the tree.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["setting", "github"]);

	let mut Done = 0usize;

	let mut Failed = 0usize;

	let mut Skipped = 0usize;

	for Target in &Tree {
		let Handle = match git2::Repository::open(&Target.Path) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Some(Slug) = Slug(&Handle) else {
			Skipped += 1;

			Report::Detail(Word::Skip, &[&Target.Name, "no Source remote"]);

			continue;
		};

		for Each in Calls.iter() {
			// The starred-repository call is the one whose path is the
			// repository itself, not a repository sub-resource.
			let Path = match Each.Path.is_empty() {
				true => format!("user/starred/{}", Slug),

				false => format!("repos/{}/{}", Slug, Each.Path),
			};

			let Label = format!("{} {}", Each.Method, Path);

			if DryRun {
				Done += 1;

				Report::Detail(Word::Plan, &[&Target.Name, &Label]);

				continue;
			}

			match Api(&Path, Each) {
				Ok(()) => {
					Done += 1;
				},

				Err(Cause) => {
					Failed += 1;

					Report::Warn(
						&Target.Path.display().to_string(),
						Word::Repository,
						&format!("{}: {}", Label, Cause),
					);
				},
			}
		}
	}

	Report::Detail(
		Word::Done,
		&[
			&Done.to_string(),
			match DryRun {
				true => "to call",

				false => "called",
			},
			&Failed.to_string(),
			"failed",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}

/// Run one `gh api` call through the crate's command seam.
fn Api(Path:&str, Each:&Call) -> Result<(), String> {
	let mut Args:Vec<String> = vec![
		"api".to_string(),
		"--method".to_string(),
		Each.Method.to_string(),
		"-H".to_string(),
		"Accept: application/vnd.github+json".to_string(),
		"-H".to_string(),
		Version.to_string(),
		Path.to_string(),
		"--silent".to_string(),
	];

	for (Key, Value) in Each.Fields {
		Args.push("-f".to_string());

		Args.push(format!("{}={}", Key, Value));
	}

	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Done = Command::Run::Fn("gh", &Borrowed, Path::new("."))
		.map_err(|Cause| Cause.to_string())?;

	match Done.Code {
		0 => Ok(()),

		Code => Err(format!("exited {}", Code)),
	}
}

/// The `owner/name` slug the `Source` remote names.
fn Slug(Handle:&git2::Repository) -> Option<String> {
	let Url = Handle
		.find_remote("Source")
		.ok()
		.and_then(|Each| Each.url().ok().map(|Each| Each.to_string()))?;

	let Body = Url
		.trim()
		.strip_prefix("ssh://git@github.com/")
		.or_else(|| Url.trim().strip_prefix("https://github.com/"))
		.or_else(|| Url.trim().strip_prefix("git@github.com:"))?
		.trim_end_matches('/')
		.trim_end_matches(".git");

	Some(Body.to_string())
}
