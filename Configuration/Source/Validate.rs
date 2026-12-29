//! # Validate: the static validation framework behind `Maintain Validate`
//!
//! ## Contract
//!
//! - `Run(&Options::Struct) -> Report::Report`: runs the selected validators
//!   from `Registry::All` in execution order, prefixes every result with
//!   `[<validator>]`, reports an unknown `--Only` name as an error row, and
//!   isolates a panicking validator as a `[<validator>] validator crashed`
//!   error row so one broken check cannot hide the others.
//! - `Report::Report`: the shared `{ Name, Results }` shape; every validator
//!   pushes `Error`, `Warning`, `Info` or `Pass` rows through it.
//! - `Command::Fn`: the `Maintain Validate` handler; parses nothing itself (the
//!   clap `Validate` variant owns flag spelling) and returns
//!   `Generator::Runtime::Error::Enum::Refused` when the run fails, which the binary turns
//!   into exit code 1. Clap refuses bad flags with exit code 2.
//! - `Proactor` (behind the `Reactor` Cargo feature): a single-owner completion
//!   session that owns one validation job per registered validator as a typed
//!   `Reactor::Operation::Operations` entry over bounded lanes/permits, with
//!   typed `Report` results, single-flight per `(validator, root, options)`
//!   within a session generation, cancellation/timeout/stale-generation
//!   rejection, bounded mailbox/ledger/counters and `Latest<Arc<Snapshot>>`
//!   progress observation. It wraps `Registry::Find` + `Checker::Run`; no
//!   validator is re-implemented.
//! - `Run_Gated`: the opt-in dispatch used by `Validate::Command` and the
//!   `Gate::Derivation::ValidationHarnessCheck` row. It runs the selected
//!   validators through `Proactor::Run` only when this build has the `Reactor`
//!   feature and `LAND_REACTOR_VALIDATE` is truthy; otherwise it calls `Run`
//!   unchanged, so the default synchronous pipeline is untouched.
//! - `Select`: the deterministic change-impact selection over the existing
//!   `Registry` generator/derivation rows, `VerificationMatrix` rows and the
//!   explicit validator/gate input declarations (files, owners, digests); it
//!   selects impacted validators, gates, unit/vitest anchors, scenarios and
//!   packaged probes from `--Changed`, `--Affected`, `--Owner` and
//!   `--Generator`, explains every selected check and falls back to the full
//!   matrix for unmapped changed files.
//! - `MUST` keep every validator read-only unless `--UpdateBaseline` (ratchet
//!   baseline) is set; the baseline owners are the only writers (mechanism:
//!   `Check::Shared_Framework` and the ratchet baseline writers own the only
//!   `Write_JSON` calls).
//! - `MUST` reuse the repository's real parsers: `toml`, `serde_json`, `syn`
//!   and the shared OXC `Syntactic::TypeScript::Parse::File` boundary; no
//!   validator pattern-matches source text where a parser answers.
//! - `MUST NOT` duplicate the Node `Script/Validate/**` scripts: they were
//!   removed when this module landed; the baseline data now lives under
//!   `Element/Maintain/Configuration/Validate/Baseline`.
//!
//! ## Limits
//!
//! - The `knowledge-dce` validator independently re-derives the expected sets
//!   from authored sources; stage-key freshness and the canonical PlanDigest
//!   owner remain the knowledge-DCE generator's `--Check`.
//! - The `fact-keys` validator independently re-derives the expected sets from
//!   protocol facts and `Route.rs`; `Maintain FactKeys --Check` owns generator
//!   freshness.
//! - Tauri ACL/permissions/CSP/command-registry/MIME validation is owned by the
//!   Tauri tooling checks, not by `tauri-config`.

pub mod Check;

pub mod Command;

pub mod Derivation;

pub mod Options;

pub mod Parse;

pub mod Registry;

pub mod Report;

pub mod Repository;

pub mod Select;

#[cfg(feature = "Reactor")]
pub mod Proactor;

/// Run every selected validator and return one aggregated report.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Only = Options.Only_Names();

	let Checkers = Registry::All();

	let Known:Vec<String> =
		Checkers.iter().map(|Each| Each.Name.to_string()).collect();

	let mut Results:Vec<Report::Result> = Vec::new();

	let mut Ran:Vec<String> = Vec::new();

	if let Some(Only) = &Only {
		for Name in Only {
			if !Known.iter().any(|Each| Each == Name) {
				Results.push(Report::Result {
					Check:format!("[validate] unknown validator '{Name}'"),
					Detail:format!("known: {}", Known.join(", ")),
					Level:Report::Level::Error,
				});
			}
		}
	}

	for Checker in &Checkers {
		if let Some(Only) = &Only {
			if !Only.iter().any(|Each| Each == Checker.Name) {
				continue;
			}
		}

		match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			(Checker.Run)(Options)
		})) {
			Ok(Report) => {
				Ran.push(Checker.Name.to_string());

				for Each in Report.Results {
					Results.push(Report::Result {
						Check:format!("[{}] {}", Checker.Name, Each.Check),
						Detail:Each.Detail,
						Level:Each.Level,
					});
				}
			},

			Err(Cause) => {
				let Detail = match Cause.downcast_ref::<&str>() {
					Some(Message) => (*Message).to_string(),

					None => {
						match Cause.downcast_ref::<String>() {
							Some(Message) => Message.clone(),

							None => String::from("validator panicked"),
						}
					},
				};

				Results.push(Report::Result {
					Check:format!("[{}] validator crashed", Checker.Name),
					Detail,
					Level:Report::Level::Error,
				});
			},
		}
	}

	Report::Report { Name:format!("validate ({})", Ran.join(", ")), Results }
}

/// Run every selected validator through the opt-in validation proactor when
/// this build has the `Reactor` feature and `LAND_REACTOR_VALIDATE` is truthy;
/// otherwise run the synchronous `Run` unchanged.
pub fn Run_Gated(Options:&Options::Struct) -> Report::Report {
	#[cfg(feature = "Reactor")]
	{
		if Proactor::Requested() {
			return Proactor::Run(Options);
		}
	}

	Run(Options)
}

/// The names of every registered validator, in execution order.
pub fn Known_Names() -> Vec<&'static str> {
	Registry::All().into_iter().map(|Each| Each.Name).collect()
}
