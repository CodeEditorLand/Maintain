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
//! Schema index: `Setting` declares the operation, its calls and its `API`
//! relation.

use std::path::Path;

use ::Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

pub mod API {
	//! # Repository::Setting::API: build and run one `gh api` call
	//!
	//! ## What this is
	//!
	//! The argument list one repository setting needs - method, JSON accept
	//! header, API version, path, `--silent`, then one `-f key=value` per field
	//! - handed to the shared `gh` seam.
	//!
	//! ## Why it exists
	//!
	//! The six settings are one call shape with different fields. Keeping the
	//! shape here means `Setting` names only the calls, and the invocation
	//! itself is the same one `Rename` and `Default` use.
	//!
	//! ## What it refuses
	//!
	//! - A shell: the arguments are a list.
	//! - A second seam: the run is delegated to `GitHub::API`, so the program
	//!   and stdin policy stay in one place.
	//!
	//! Implementation detail: `Fn` is the only function here.

	/// Run one `gh api` call through the crate's command seam.
	pub fn Fn(Path:&str, Each:&super::Call) -> Result<(), String> {
		let mut Args:Vec<String> = vec![
			"api".to_string(),
			"--method".to_string(),
			Each.Method.to_string(),
			"-H".to_string(),
			"Accept: application/vnd.github+json".to_string(),
			"-H".to_string(),
			super::Version.to_string(),
			Path.to_string(),
			"--silent".to_string(),
		];

		for (Key, Value) in Each.Field {
			Args.push("-f".to_string());

			Args.push(format!("{}={}", Key, Value));
		}

		crate::Repository::GitHub::API::Fn(&Args)
	}
}

/// The version header every call carries.
const Version:&str = "X-GitHub-Api-Version: 2022-11-28";

/// One `gh api` call: method, path suffix, and the fields it sends.
pub struct Call {
	Method:&'static str,

	Path:&'static str,

	Field:&'static [(&'static str, &'static str)],
}

/// The six calls one repository receives, in the order the shell issued them.
const Calls:[Call; 6] = [
	Call { Method:"DELETE", Path:"branches/Current/protection", Field:&[] },
	Call { Method:"DELETE", Path:"branches/Previous/protection", Field:&[] },
	Call {
		Method:"PUT",

		Path:"actions/permissions/access",

		Field:&[("access_level", "organization")],
	},
	Call { Method:"PUT", Path:"", Field:&[] },
	Call {
		Method:"PUT",

		Path:"actions/permissions/workflow",

		Field:&[
			("default_workflow_permissions", "write"),
			("can_approve_pull_request_reviews", "true"),
		],
	},
	Call {
		Method:"PUT",

		Path:"actions/permissions",

		Field:&[("enabled", "true"), ("allowed_actions", "all")],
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
		let Handle = M!(Take_Ok_Or(
			crate::Repository::Handle::Fn(Target),
			Found,
			_,
			continue
		));

		let Slug =
			M!(Let_Some(crate::Repository::URL::Slug::Fn(&Handle), Slug, {
				Skipped += 1;

				Report::Detail(Word::Skip, &[&Target.Name, "no Source remote"]);

				continue;
			}));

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

			match API::Fn(&Path, Each) {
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
			crate::Runtime::Report::Phase::Fn(DryRun, "to call", "called"),
			&Failed.to_string(),
			"failed",
			&Skipped.to_string(),
			"skipped",
		],
	);

	Ok(())
}
