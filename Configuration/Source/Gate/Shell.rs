//! # Gate::Shell: explicit decisions for every repository shell script
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>) -> Vec<Outcome>`: returns one named `Outcome` for each
//!   shell decision:
//!   - `ShellAllowlist`: every `.sh` under `Element/` or `Substrate/` is named
//!     `Run.sh` or `prepublishOnly.sh`.
//!   - `ShellShebang`: every `.sh` starts with `#!/usr/bin/env sh`.
//!   - `ShellInvocation`: every `package.json` script that names a `.sh` file
//!     invokes it with `sh`.
//! - `MUST` walk the tree fresh on each call and never keep a hand list of
//!   scripts (mechanism: `Hosted::Walk::FilesAnySkipping::Fn` and
//!   `Hosted::Walk::Entries::Fn`).
//! - `MUST` report every offending path/script in the outcome detail and never
//!   stop at the first violation (mechanism: collect then join).
//! - `MUST NOT` execute any shell script or package script (mechanism:
//!   read-only file reads only).
//!
//! ## Limits
//!
//! - Does not inspect shell scripts outside `Element/` and `Substrate/`.
//! - Does not validate script bodies beyond the shebang and package invocation
//!   decision.
//! - Skips the shared `Runtime::Walk::Skip` directory fence while walking; the
//!   `Skip` leaf is a generated projection of that owner.

mod Allowed;

mod Shebang;

mod Skip;

mod Scripts;

mod Allowlist;

mod Shebang_Check;

mod Invocation;

/// Run the shell decision gates for one Land root.
pub fn Fn(LandRoot:&Path) -> Vec<Outcome> {

	vec![
		Outcome::New(
			"ShellAllowlist",

			crate::Gate::Shell::Allowlist::Fn(LandRoot),
		),

		Outcome::New(
			"ShellShebang",

			crate::Gate::Shell::Shebang_Check::Fn(LandRoot),
		),

		Outcome::New(
			"ShellInvocation",

			crate::Gate::Shell::Invocation::Fn(LandRoot),
		),
	]
}

use std::path::Path;

use crate::Gate::Outcome::GateOutcomeRow as Outcome;
