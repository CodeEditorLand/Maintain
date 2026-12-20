//! # Repository::Setting: the GitHub settings every fork of ours carries
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()>`: for every
//!   repository in `Scope::Fn`, resolve its `Source` slug and apply the six `gh
//!   api` calls in `Calls` - drop branch protection from `Current` and
//!   `Previous`, raise Actions access to the organisation, star the repository,
//!   set workflow permissions to write, and enable Actions with all actions
//!   allowed.
//! - `Call { Method, Path, Field }`: one `gh api` call - its method, path
//!   suffix and the `-f key=value` pairs it sends; an empty `Path` names the
//!   starred-repository call.
//! - `MUST` resolve the slug from the `Source` remote (mechanism:
//!   `URL::Slug::Fn`); a repository without one is reported and skipped
//!   (mechanism: `Let_Some` -> `Skipped += 1`, `continue`).
//! - `MUST NOT` call GitHub when `DryRun` is true; each call is reported as a
//!   plan (mechanism: `if DryRun` -> `Report::Detail`, `continue`).
//! - `MUST NOT` stop on a failed call; it is warned and counted, and the next
//!   repository follows (mechanism: `match API::Fn` -> `Report::Warn`).
//! - `MUST` route every call through `Runtime::Command` (mechanism: `API::Fn`
//!   delegates to `GitHub::API::Fn`, the crate's one `gh` seam).
//! - Refuses a scope failure by returning it (mechanism: `Result` via `?`).
//!
//! ## Limits
//!
//! - Does not create or fork a repository; it only edits settings of an
//!   existing fork.
//! - Does not verify that a call had an effect; it counts the exit status only.
//! - Does not read the settings back.
//!
//! Because: a freshly forked repository inherits its parent's protection and
//! Action policy, and both are wrong for a mirror that is force-pushed and
//! built from CI.
//!
//! Cohesive mechanism: `Fn`, `Call`, `Calls`, `Version` and `API::Fn` share
//! the one settings table; `API::Fn` builds the argument list of one row.

use std::path::Path;

use Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

pub mod API {
	//! # Repository::Setting::API: build and run one `gh api` call
	//!
	//! ## Contract
	//!
	//! - `Fn(Path:&str, Each:&super::Call) -> Result<(), String>`: build the
	//!   argument list - `api`, `--method`, the JSON accept header, the
	//!   `Version` header, the path, `--silent`, then one `-f key=value` per
	//!   field - and run it through `GitHub::API::Fn`.
	//! - `MUST` pass the arguments as a list, never through a shell (mechanism:
	//!   `&[String]` handed to the seam).
	//! - Refuses a spawn or non-zero-exit failure as `Err(String)` (mechanism:
	//!   `Result` from `GitHub::API::Fn`).
	//!
	//! ## Limits
	//!
	//! - Does not build a URL; `Path` is the whole API path the caller
	//!   computed.
	//! - Does not parse or validate the response; `--silent` discards it.

	/// Run one `gh api` call through the crate's command seam.
	///
	/// # Errors
	///
	/// Returns the error text from `GitHub::API::Fn` when `gh` cannot be
	/// started or exits non-zero.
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

	/// The HTTP method of the call.
	Method:&'static str,

	/// The API path suffix under `repos/<owner>/<repository>/`, or empty for
	/// the starred-repository call.
	Path:&'static str,

	/// The `-f key=value` pairs the call sends.
	Field:&'static [(&'static str, &'static str)],
}

/// The six calls one repository receives, in the order the shell issued them.
const Calls:[Call; 6] = [
	Call { Field:&[], Method:"DELETE", Path:"branches/Current/protection" },

	Call { Field:&[], Method:"DELETE", Path:"branches/Previous/protection" },

	Call {

		Field:&[("access_level", "organization")],

		Method:"PUT",

		Path:"actions/permissions/access",
	},

	Call { Field:&[], Method:"PUT", Path:"" },

	Call {

		Field:&[
			("default_workflow_permissions", "write"),

			("can_approve_pull_request_reviews", "true"),
		],

		Method:"PUT",

		Path:"actions/permissions/workflow",
	},

	Call {

		Field:&[("enabled", "true"), ("allowed_actions", "all")],

		Method:"PUT",

		Path:"actions/permissions",
	},
];

/// Apply the GitHub settings of every repository of the tree.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved.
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
