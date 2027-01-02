//! # Validate: the static validation framework behind `Maintain Validate`
//!
//! ## Contract
//!
//! - `Run(&ValidateModel::Options::Struct) -> ValidateModel::Report::Report`:
//!   runs the selected validators from `Registry::All` in execution order,
//!   prefixes every result with `[<validator>]`, reports an unknown `--Only`
//!   name as an error row, and isolates a panicking validator as a
//!   `[<validator>] validator crashed` error row so one broken check cannot
//!   hide the others. Independent validators run concurrently on the shared
//!   Maintain rayon pool through `Runtime::Pool::Ordered::Fn::Fn` (bounded by
//!   the memory-aware Maintain topology) over one shared
//!   `Incremental::Session`; the settled outcomes are folded in registry order,
//!   so the aggregated report is identical to a sequential pass. Pool workers
//!   inherit an active full/release bypass scope through
//!   `Incremental::Bypass_Scope::Inherit` (and the proactor receives
//!   `No_Cache`), so nested verification caches never reuse or record during
//!   full runs. `--Update_Baseline` runs stay sequential and bypass incremental
//!   reuse; no retained validator currently writes a ratchet baseline.
//! - `Incremental`: the shared verification-outcome cache over the existing
//!   `Hosted::Stage::Cache`; `Run` and `Proactor::Run_Registry` both call
//!   `Incremental::Run_Validator`, which replays an exact cached passing report
//!   when the validator's declared input/owner/generator/configuration digests
//!   are unchanged and otherwise runs the existing `Checker.Run` body and
//!   records a passing report. Failed outcomes and `--UpdateBaseline` runs are
//!   never cached.
//! - `Report`, `Options`, `Repository` and `Parse` live in the lower
//!   `ValidateModel` leaf crate so validators and Maintain contexts read the
//!   shared report, flag, repository and parser owners without compiling the
//!   Validate framework; `ValidateModel::Report::Report` is the shared `{ Name,
//!   Results }` shape every validator pushes rows through.
//! - `Command::Fn`: the `Maintain Validate` handler; parses nothing itself (the
//!   clap `Validate` variant owns flag spelling) and returns
//!   `Generator::Runtime::Error::Enum::Refused` when the run fails, which the
//!   binary turns into exit code 1. Clap refuses bad flags with exit code 2.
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
//! - `Impact`: the incremental impact graph owner mapping changed
//!   upstream/source files -> `Rest::Fact::Family` fact families -> generated
//!   artifacts -> owning generators/derivations -> validators, gates, matrix
//!   rows and tests; selection columns come from `Select` unchanged, stages
//!   from `Build::Pipeline::Graph::Affected::Fn`, shards from `Store::Shard` through
//!   `Shard`, and the compact typed graph rows persist through
//!   `Hosted::Stage::Cache` (`Impact::Persist`/`Impact::Load`).
//! - `MUST` keep every retained validator read-only; no retained validator
//!   currently writes a ratchet baseline (the former `Validate/Baseline/*.json`
//!   files were removed with the scrapped validators). The generic
//!   `--UpdateBaseline` runner option stays sequential and bypasses reuse.
//! - `MUST` reuse the repository's real parsers: `toml`, `serde_json`, `syn`
//!   and the shared OXC `Syntactic::TypeScript::Parse::File` boundary; no
//!   validator pattern-matches source text where a parser answers.
//! - `MUST NOT` duplicate the Node `Script/Validate/**` scripts: they were
//!   removed when this module landed. Only the harness configuration
//!   `Element/Maintain/Configuration/Validate/Derivations.json` remains.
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

pub mod Certificate;

pub mod Check;

pub mod Command;

pub mod Derivation;

pub mod Impact;

pub mod Incremental;

pub mod Registry;

pub mod Rust_Source;

pub mod Select;

pub mod Shard;

#[cfg(feature = "Reactor")]
pub mod Proactor;

/// Best-effort bounded GC over the shared verification ledger after a cached
/// validation run: one `Prune_With_Dead_Except` pass covers the Validate and
/// Validate.Certificate namespaces; active validator rows are kept when every
/// validator ran, removed validators and retired certificate manifest paths are
/// pruned, and corrupt/excess rows are bounded. Full/Release (`No_Cache`) and
/// bypass scopes never prune or record outcomes.
pub(crate) fn Prune_Ledger(Options: &Options::ValidateModelOptionsRow) {
	if Options.No_Cache || Incremental::Bypass_Active() {
		return;
	}

	let Root = Options.Root_Path();

	let Active: Option<Vec<String>> = match Options.Only_Names() {
		None => {
			Some(
				Registry::All()
					.into_iter()
					.map(|Each| Each.Name.to_string())
					.collect(),
			)
		},

		Some(_) => None,
	};

	let Certificate_Paths = crate::Validate::Certificate::Active_Paths();

	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		match Entry.Namespace.as_str() {
			"maintain-validate" => {
				Active.as_ref().is_some_and(|Names| {
					!Names.iter().any(|Each| Each == &Entry.Name)
				})
			},

			"maintain-validate-certificate" => {
				crate::Validate::Certificate::Removed(
					&Entry.Name,
					&Certificate_Paths,
				)
			},

			_ => false,
		}
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Excluded: Vec<&str> = Incremental::Verification_Namespaces
		.iter()
		.copied()
		.filter(|Each| {
			!matches!(
				*Each,
				"maintain-validate" | "maintain-validate-certificate"
			)
		})
		.collect();

	let _ = Incremental::Prune_With_Dead_Except(
		&Root,
		"",
		None,
		Incremental::Maximum_Entries,
		Some(Extra_Ref),
		&Excluded,
	);
}

/// Run every selected validator and return one aggregated report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Only = Options.Only_Names();

	let Checkers = Registry::All();

	let Known: Vec<String> =
		Checkers.iter().map(|Each| Each.Name.to_string()).collect();

	let mut Results: Vec<Report::Result> = Vec::new();

	let mut Ran: Vec<String> = Vec::new();

	if let Some(Only) = &Only {
		for Name in Only {
			if !Known.iter().any(|Each| Each == Name) {
				Results.push(Report::Result {
					Check: format!("[validate] unknown validator '{Name}'"),
					Detail: format!("known: {}", Known.join(", ")),
					Level: Report::Level::Error,
				});
			}
		}
	}

	let Selected: Vec<Registry::Checker> = Checkers
		.iter()
		.filter(|Checker| {
			match &Only {
				Some(Only) => Only.iter().any(|Each| Each == Checker.Name),

				None => true,
			}
		})
		.copied()
		.collect();

	let Session = Incremental::Session::New(&Options.Root_Path());

	// Independent validators run concurrently on the shared Maintain rayon
	// pool; the outcomes are folded below in registry order. Baseline-update
	// runs stay sequential because their ratchet writers own shared baseline
	// files, and a single selection needs no pool dispatch.
	let Settled: Vec<Settled> =
		if Options.Update_Baseline || Selected.len() <= 1 {
			Selected
				.iter()
				.map(|Checker| Evaluate(&Session, Checker, Options))
				.collect()
		} else {
			let Bypass = Incremental::Bypass_Active();

			::Runtime::Pool::Ordered::Fn::Fn(&Selected, |Checker| {
				// Inherit an outer full/release bypass on this pool worker; the
				// thread-local scope is not propagated by the pool itself.
				let _Bypass = Incremental::Bypass_Scope::Inherit(Bypass);

				Ok::<Settled, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					Evaluate(&Session, Checker, Options),
				)
			})
			.unwrap_or_else(|_| {
				Selected
					.iter()
					.map(|Checker| Evaluate(&Session, Checker, Options))
					.collect()
			})
		};

	for Each in Settled {
		match Each {
			Settled::Validated { Name, Report } => {
				Ran.push(Name.to_string());

				for Each in Report.Results {
					Results.push(Report::Result {
						Check: format!("[{Name}] {}", Each.Check),
						Detail: Each.Detail,
						Level: Each.Level,
					});
				}
			},

			Settled::Crashed { Name, Detail } => {
				Results.push(Report::Result {
					Check: format!("[{Name}] validator crashed"),
					Detail,
					Level: Report::Level::Error,
				});
			},
		}
	}

	let Combined = Report::Report {
		Name: format!("validate ({})", Ran.join(", ")),

		Results,
	};

	if !Ran.is_empty()
		&& !Combined
			.Results
			.iter()
			.any(|Each| Each.Level == Report::Level::Error)
	{
		Prune_Ledger(Options);
	}

	Combined
}

/// One validator's settled outcome, folded in registry order after the
/// parallel pass.
enum Settled {
	/// The validator returned its report.
	Validated { Name: &'static str, Report: Report::Report },

	/// The validator panicked; the message is the caught payload.
	Crashed { Name: &'static str, Detail: String },
}

/// Run one validator with panic isolation and classify its outcome. The
/// existing `Checker.Run` body and the shared incremental outcome cache are
/// reached through `Incremental::Run_Validator`; no validator is
/// re-implemented here.
fn Evaluate(
	Session: &Incremental::Session,

	Checker: &Registry::Checker,

	Options: &Options::ValidateModelOptionsRow,
) -> Settled {
	match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
		Incremental::Run_Validator(Session, Checker, Options)
	})) {
		Ok(Report) => Settled::Validated { Name: Checker.Name, Report },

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

			Settled::Crashed { Name: Checker.Name, Detail }
		},
	}
}

/// Run every selected validator through the opt-in validation proactor when
/// this build has the `Reactor` feature and `LAND_REACTOR_VALIDATE` is truthy;
/// otherwise run the synchronous `Run` unchanged.
pub fn Run_Gated(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	#[cfg(feature = "Reactor")]
	{
		if Proactor::Requested() {
			// Carry an outer full/release bypass into proactor workers through
			// Options.No_Cache so Run_Validator enters its own bypass scope.
			let Propagated = (Incremental::Bypass_Active()
				&& !Options.No_Cache)
				.then(|| {
					Options::ValidateModelOptionsRow {
						No_Cache: true,

						..(*Options).clone()
					}
				});

			let Effective = Propagated.as_ref().unwrap_or(Options);

			return Proactor::Run(Effective);
		}
	}

	Run(Options)
}

/// The names of every registered validator, in execution order.
pub fn Known_Names() -> Vec<&'static str> {
	Registry::All().into_iter().map(|Each| Each.Name).collect()
}

use ::ValidateModel::{Options, Report};
