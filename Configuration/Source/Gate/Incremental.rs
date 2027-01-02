//! # Gate::Incremental: change-impact selection and cached pass outcomes for Gate
//!
//! ## Contract
//!
//! - `Run_Request(Root, &Select::Request) -> Result<Run_Result, String>`:
//!   builds the deterministic `Validate::Select::Plan` over the existing
//!   `Registry::Validators::Fn`, `Registry::Derivation::Gates::Fn`,
//!   `VerificationMatrix::Registry::Gate_Inputs`, `Gate::Checks` and generation
//!   ledger metadata and runs only the selected checks:
//!   - `Mode::Selected`: selected `Gate::Checks` rows and selected
//!     `Registry::Derivation::Gates::Fn` rows run through
//!     `Incremental::Session`; selected validators run through
//!     `Validate::Run_Gated` with `--Only` set to the selected validator names
//!     and collapse into one `ValidationHarnessCheck` outcome (unless that
//!     derivation gate itself is selected, in which case it runs the whole
//!     registry through its own cached validators).
//!   - `Mode::Unchanged`: no check is impacted; zero outcomes are returned.
//!   - `Mode::Full` / `Mode::Full_Fallback`: the complete check set runs
//!     uncached so an unmapped changed file can never be hidden by a stale
//!     pass.
//! - `Run_All(Root, Cached)`: every `Gate::Checks` row in order followed by
//!   every `Registry::Derivation::Gates::Fn` row in registry order; `Gate::Fn`
//!   uses this on a stage-cache miss and the incremental fallback uses it
//!   uncached. The outcome names and order are identical to the former
//!   monolithic `Gate_Inner` plus `Gate::Derivation::Fn`.
//! - `Run_Selected_Names(Root, Gate_Names, Validator_Names, Cached)`: the one
//!   selected-check execution loop; registry order is preserved regardless of
//!   selection order, every selected name yields one outcome (an unknown
//!   selected gate yields a failing `UnknownGate:<name>` outcome instead of
//!   being dropped), and every check runs even after another check fails.
//!   Independent checks run concurrently on the shared Maintain rayon pool
//!   through `Runtime::Pool::Ordered::Fn::Fn` over one shared
//!   `Validate::Incremental::Session`, and their outcomes are folded in
//!   `Gate::Checks` order followed by derivation-gate registry order;
//!   unknown-gate rows follow in input order and the `ValidationHarnessCheck`
//!   outcome stays last unless that gate itself was selected.
//! - Cached pass outcomes: a cacheable check builds its semantic identity from
//!   `Validate::Incremental::Session::Identity` (declared inputs + owner roots
//!   + related ledger outputs + harness source inputs + generator identity +
//!   configuration digest) in the existing `Hosted::Stage::Cache` namespace
//!   `maintain-gate` and records a single virtual pass row only when the check
//!   passes. A hit replays `Outcome::New(Name, Ok(()))` without running the
//!   check body; a miss runs the same existing owner runner and records only a
//!   pass. Failed outcomes are never recorded.
//! - `MUST NOT` weaken a gate: every check name and runner is unchanged;
//!   uncacheable checks and full/fallback runs always execute the body; a
//!   disabled cache (`LAND_REACTOR_BUILD=0`) makes every probe a
//!   `Cache_Disabled` miss and writes no marker.
//! - Per-check stage telemetry is recorded as `Maintain.Gate.<Name>` with
//!   `Hit`/`Miss`/`Uncached`, `Why_Rebuilt`, input digest and pass output
//!   digest.
//!
//! ## Limits
//!
//! - Mechanism-only exception: `Run_Result` is the incremental runner's
//!   selection/outcome bundle, not a parallel row type; its `Outcomes` are
//!   canonical `Gate::Outcome::GateOutcome` Containers
//!   (`Container<GateOutcomeKind>`) and `Plan` is the canonical
//!   `Validate::Select::Plan`; caching, selection and bounded concurrency are
//!   shared operational primitives around those Container rows.
//! - `--Plan` printing and `--Changed` git discovery stay in `Validate::Select`
//!   / `Validate::Command`; this module consumes a built plan or a request and
//!   never runs git itself except through `Select::Build` for `Changed: true`.
//! - Only pass outcomes are cached; a check that failed always runs again.
//! - Pure in-memory checks and checks with incomplete cheap input contracts are
//!   `Cache: false` in `Gate::Checks`; they still narrow by selection.

/// One incremental Gate run: outcomes plus the deterministic selection plan.
pub struct Run_Result {
	/// Gate outcome rows in execution order.
	pub Outcomes: Vec<crate::Gate::Outcome::GateOutcomeRow>,

	/// The change-impact plan the outcomes were selected from.
	pub Plan: crate::Validate::Select::Plan,
}

/// Build the selection plan for `Request` and run only its impacted checks.
pub fn Run_Request(
	Root: &std::path::Path,

	Request: &crate::Validate::Select::Request,
) -> Result<Run_Result, String> {
	let Plan = crate::Validate::Select::Build(Root, Request)?;

	let Outcomes = Run_With_Plan(Root, &Plan, true);

	Ok(Run_Result { Outcomes, Plan })
}

/// Run the checks selected by an already built plan.
pub fn Run_With_Plan(
	Root: &std::path::Path,

	Plan: &crate::Validate::Select::Plan,

	Cached: bool,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	match Plan.Mode {
		crate::Validate::Select::Mode::Unchanged => Vec::new(),

		crate::Validate::Select::Mode::Full
		| crate::Validate::Select::Mode::Full_Fallback => Run_All(Root, false),

		crate::Validate::Select::Mode::Selected => {
			let Gate_Names: Vec<String> =
				Plan.Gates.iter().map(|Each| Each.Name.clone()).collect();

			let Validator_Names: Vec<String> =
				Plan.Validators.iter().map(|Each| Each.Name.clone()).collect();

			Run_Selected_Names(Root, &Gate_Names, &Validator_Names, Cached)
		},
	}
}

/// Run every Gate check and derivation gate with every cache bypassed; used
/// by `--Full` / `--Release` so the complete matrix runs fresh and never
/// narrows. Clears the process-local last-prune snapshot (pending invalidation
/// preserved) before running because no prune runs on this path, so a
/// full/release Gate report never presents a previous cycle's prune.
pub fn Run_Full_Uncached(
	Root: &std::path::Path,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	crate::Validate::Incremental::Clear_Last_Prune();

	let (Outcomes, Measured) = Hosted::Stage::Measure(|| {
		let _Bypass = crate::Validate::Incremental::Bypass_Scope::Enter();

		Run_All(Root, false)
	});

	let Passed = Outcomes.iter().filter(|Each| Each.Passed).count();

	let Failed = Outcomes.len().saturating_sub(Passed);

	let Names: Vec<&str> =
		Outcomes.iter().map(|Each| Each.Name.as_str()).collect();

	let Rows: Vec<String> = Outcomes
		.iter()
		.map(|Each| format!("{}:{}:{}", Each.Name, Each.Passed, Each.Detail))
		.collect();

	let Row_Refs: Vec<&str> = Rows.iter().map(String::as_str).collect();

	let Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Cache_Disabled,
	)
	.With_Input(Hosted::Stage::Digest_Parts(&Names))
	.With_Output(Hosted::Stage::Digest_Parts(&Row_Refs))
	.With_Success(Failed == 0);

	::Generator::Stage::Record(
		"Maintain.Gate",
		"Element/Maintain/Configuration/Source/Gate.rs",
		Measured,
		Detail,
	);

	let Selection =
		crate::Performance::Metrics::Selection::Counts::Struct::Full_With_Impact(Root);

	let _ = crate::Performance::Metrics::Emit::Process::With_Bypass(
		Root, Selection, None, true,
	);

	Outcomes
}

/// Run every Gate check and every derivation gate in registry order.
pub fn Run_All(
	Root: &std::path::Path,

	Cached: bool,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	let mut Gate_Names: Vec<String> = Vec::new();

	for Check in crate::Gate::Checks::All() {
		Gate_Names.push(Check.Name.to_string());
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		Gate_Names.push(Gate.Name.to_string());
	}

	Run_Selected_Names(Root, &Gate_Names, &[], Cached)
}

/// Run the selected Gate checks and derivation gates in registry order, then
/// the selected validators as one `ValidationHarnessCheck` outcome.
pub fn Run_Selected_Names(
	Root: &std::path::Path,

	Gate_Names: &[String],

	Validator_Names: &[String],

	Cached: bool,
) -> Vec<crate::Gate::Outcome::GateOutcomeRow> {
	let Session = crate::Validate::Incremental::Session::New(Root);

	#[derive(Clone, Copy)]
	enum Selected<'a> {
		Check(&'a crate::Gate::Checks::Check),

		Derivation(&'a crate::Registry::Derivation::Gate::Struct),
	}

	let mut Work: Vec<Selected<'_>> = Vec::new();

	let mut Known_Gates: Vec<String> = Vec::new();

	for Check in crate::Gate::Checks::All() {
		Known_Gates.push(Check.Name.to_string());

		if Gate_Names.iter().any(|Each| Each == Check.Name) {
			Work.push(Selected::Check(Check));
		}
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		Known_Gates.push(Gate.Name.to_string());

		if Gate_Names.iter().any(|Each| Each == Gate.Name) {
			Work.push(Selected::Derivation(Gate));
		}
	}

	// Every selected check is a read-only runner over its own declared inputs
	// (the shared stage cache keys are independent), so the checks run
	// concurrently and the ordered executor folds their outcomes back into
	// registry order; a cache or body failure stays that check's own outcome.
	let Bypass = crate::Validate::Incremental::Bypass_Active();

	let Settled: Vec<crate::Gate::Outcome::GateOutcomeRow> =
		::Runtime::Pool::Ordered::Fn::Fn(&Work, |Each| {
			// Inherit an outer full/release bypass on this pool worker; the
			// thread-local scope is not propagated by the pool itself.
			let _Bypass =
				crate::Validate::Incremental::Bypass_Scope::Inherit(Bypass);

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				match *Each {
					Selected::Check(Check) => {
						Run_Check(Root, &Session, Check, Cached)
					},

					Selected::Derivation(Gate) => {
						Run_Derivation(Root, &Session, Gate, Cached)
					},
				},
			)
		})
		.unwrap_or_else(|_| {
			Work.iter()
				.map(|Each| {
					match *Each {
						Selected::Check(Check) => {
							Run_Check(Root, &Session, Check, Cached)
						},

						Selected::Derivation(Gate) => {
							Run_Derivation(Root, &Session, Gate, Cached)
						},
					}
				})
				.collect()
		});

	let mut Outcomes: Vec<crate::Gate::Outcome::GateOutcomeRow> = Settled;

	for Name in Gate_Names {
		if !Known_Gates.iter().any(|Each| Each == Name) {
			Outcomes.push(crate::Gate::Outcome::GateOutcomeRow::New(
				&format!("UnknownGate:{Name}"),
				Err(format!(
					"selected gate `{Name}` is not a Gate::Checks row or derivation gate"
				)),
			));
		}
	}

	let Harness_Selected =
		Gate_Names.iter().any(|Each| Each == "ValidationHarnessCheck");

	if !Validator_Names.is_empty() && !Harness_Selected {
		Outcomes.push(Run_Validators(Root, Validator_Names));
	}

	// Clear any prior snapshot first so an uncached/full run or an empty-root
	// or bypass-scope no-op never leaves a previous cycle's prune report
	// visible to callers; a cached run immediately repopulates it through the
	// Gate-owned prune.
	crate::Validate::Incremental::Clear_Last_Prune();

	if Cached {
		Prune_Owned(Root);
	}

	Outcomes
}

/// Targeted prune of the Gate-owned verification namespaces (`maintain-gate`
/// and `maintain-typescript-validity`): removed Gate checks, corrupt rows and
/// the bounded per-namespace cap, in one `Prune_With_Dead_Except` pass that
/// excludes every other verification namespace. `Prune_Owned` clears the
/// process-local last-prune snapshot before its empty-root/bypass no-op guard,
/// so a direct caller (including `Gate::Fn`'s full-slot cache hit) can never
/// expose a previous cycle's snapshot when the prune does nothing and a real
/// prune repopulates it immediately. `Run_Selected_Names` also clears on every
/// call and calls this on a cached miss, so a Gate-owned namespace is pruned
/// once per cached cycle while miss/hit never double-prune and uncached runs
/// or no-ops leave no stale snapshot.
pub fn Prune_Owned(Root: &std::path::Path) {
	crate::Validate::Incremental::Clear_Last_Prune();

	if Root.as_os_str().is_empty()
		|| crate::Validate::Incremental::Bypass_Active()
	{
		return;
	}

	let Known: Vec<String> = crate::Gate::Checks::All()
		.iter()
		.map(|Each| Each.Name.to_string())
		.chain(
			crate::Registry::Derivation::Gates::Fn()
				.iter()
				.map(|Each| Each.Name.to_string()),
		)
		.collect();

	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		if Entry.Namespace != crate::Validate::Incremental::Namespace_Gate {
			return false;
		}

		let Name = Entry.Name.as_str();

		if let Some((Check, _)) = Name.split_once('/') {
			return !Known.iter().any(|Each| Each == Check);
		}

		!Known.iter().any(|Each| Each == Name)
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Excluded: Vec<&str> =
		crate::Validate::Incremental::Verification_Namespaces
			.iter()
			.copied()
			.filter(|Each| {
				!crate::Validate::Incremental::Gate_Owned_Namespaces
					.contains(Each)
			})
			.collect();

	let _ = crate::Validate::Incremental::Prune_With_Dead_Except(
		Root,
		"",
		None,
		crate::Validate::Incremental::Maximum_Entries,
		Some(Extra_Ref),
		&Excluded,
	);
}

/// Source inputs that identify the Gate runner itself so a harness change
/// invalidates every cached check outcome.
const HARNESS_INPUTS: &[&str] = &[
	"Element/Maintain/Configuration/Source/Gate.rs",
	"Element/Maintain/Configuration/Source/Gate/Checks.rs",
	"Element/Maintain/Configuration/Source/Gate/Incremental.rs",
	"Element/Maintain/Configuration/Source/Validate/Incremental.rs",
];

fn Augmented_Inputs(
	Inputs: &[::GeneratorRegistry::Input::Input_Declaration::Struct],
) -> Vec<::GeneratorRegistry::Input::Input_Declaration::Struct> {
	let mut Out: Vec<::GeneratorRegistry::Input::Input_Declaration::Struct> = Inputs.to_vec();

	for Path in HARNESS_INPUTS {
		if !Out.iter().any(|Each| {
			Each.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File
				&& Each.Value == *Path
		}) {
			Out.push(::GeneratorRegistry::Input::Input_Declaration::Struct {
				Kind: ::GeneratorRegistry::Input::Input_Kind::Enum::File,

				Value: Path,
			});
		}
	}

	Out
}

fn Run_Check(
	Root: &std::path::Path,

	Session: &crate::Validate::Incremental::Session,

	Check: &crate::Gate::Checks::Check,

	Cached: bool,
) -> crate::Gate::Outcome::GateOutcomeRow {
	let mut Inputs = Augmented_Inputs(crate::Gate::Checks::Inputs(Check.Name));

	if matches!(Check.Name, "GenerationProvenanceCheck" | "TypeScriptValidity")
	{
		for Output in crate::Validate::Incremental::All_Ledger_Outputs() {
			if !Inputs.iter().any(|Each| {
				Each.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File
					&& Each.Value == Output
			}) {
				Inputs.push(::GeneratorRegistry::Input::Input_Declaration::Struct {
					Kind: ::GeneratorRegistry::Input::Input_Kind::Enum::File,

					Value: Output,
				});
			}
		}
	}

	Run_Body(
		Root,
		Session,
		Check.Name,
		&Inputs,
		Check.Needs_Root,
		Check.Cache,
		Check.Run,
		Cached,
	)
}

fn Run_Derivation(
	Root: &std::path::Path,

	Session: &crate::Validate::Incremental::Session,

	Gate: &crate::Registry::Derivation::Gate::Struct,

	Cached: bool,
) -> crate::Gate::Outcome::GateOutcomeRow {
	let Inputs = Augmented_Inputs(Gate.Inputs);

	Run_Body(
		Root,
		Session,
		Gate.Name,
		&Inputs,
		Gate.Needs_Root,
		Cacheable_Derivation_Gate(Gate.Name),
		Gate.Run,
		Cached,
	)
}

/// Whether a derivation gate's declared inputs and related ledger outputs are
/// complete enough for a pass-outcome cache key. Gates that read compile-time
/// `include_str!` sources, performance stage-cache entries or owner size
/// budgets outside their declared inputs always run.
pub fn Cacheable_Derivation_Gate(Name: &str) -> bool {
	!matches!(
		Name,
		"ValidationHarnessCheck"
			| "PerformanceBudgetCheck"
			| "BuildIntegralityCheck"
			| "OwnershipMapCheck"
			| "BuildOrderCheck"
	)
}

#[allow(clippy::too_many_arguments)]
fn Run_Body(
	Root: &std::path::Path,

	Session: &crate::Validate::Incremental::Session,

	Name: &str,

	Inputs: &[::GeneratorRegistry::Input::Input_Declaration::Struct],

	_Needs_Root: bool,

	Cacheable: bool,

	Run: fn(&std::path::Path) -> Result<(), String>,

	Cached: bool,
) -> crate::Gate::Outcome::GateOutcomeRow {
	let (Verdict, Measured) = Hosted::Stage::Measure(|| {
		let Configuration = [
			("stage", "maintain-gate"),
			("schema", crate::Validate::Incremental::Schema),
			("gate", "check"),
		];

		let Cache_Disabled =
			Cached && Cacheable && !Hosted::Cache::Enabled::Fn();

		let Identity = match Cached && Cacheable && !Cache_Disabled {
			true => {
				Session
					.Identity(
						crate::Validate::Incremental::Namespace_Gate,
						crate::Validate::Incremental::Stage_Gate,
						Name,
						Inputs,
						&Configuration,
					)
					.ok()
			},

			false => None,
		};

		let Bypass_Body = !Cached || Cache_Disabled;

		crate::Validate::Incremental::Run_Outcome(
			Root,
			crate::Validate::Incremental::Stage_Gate,
			Name,
			Identity.as_ref(),
			Cached && Cacheable,
			|| {
				if Bypass_Body {
					let _Bypass =
						crate::Validate::Incremental::Bypass_Scope::Enter();

					Run(Root)
				} else {
					Run(Root)
				}
			},
		)
	});

	let mut Detail = Hosted::Stage::Detail::New(Verdict.Cache, Verdict.Why)
		.With_Success(Verdict.Result.is_ok());

	if let Some(Digest) = Verdict.Input_Digest.as_ref() {
		Detail = Detail.With_Input(Digest.as_str());
	}

	if let Some(Digest) = Verdict.Output_Digest.as_ref() {
		Detail = Detail.With_Output(Digest.as_str());
	}

	::Generator::Stage::Record(
		&format!("Maintain.Gate.{Name}"),
		"Element/Maintain/Configuration/Source/Gate/Incremental.rs",
		Measured,
		Detail,
	);

	crate::Gate::Outcome::GateOutcomeRow::New(Name, Verdict.Result)
}

/// Run selected validators through the shared validation cache and collapse
/// their rows into the single `ValidationHarnessCheck` gate outcome.
pub fn Run_Validators(
	Root: &std::path::Path,

	Validator_Names: &[String],
) -> crate::Gate::Outcome::GateOutcomeRow {
	let Options = ::ValidateModel::Options::ValidateModelOptionsRow {
		Root: Some(Root.to_path_buf()),

		Only: Some(Validator_Names.to_vec()),

		..::ValidateModel::Options::ValidateModelOptionsRow::default()
	};

	let Report = crate::Validate::Run_Gated(&Options);

	let Errors: Vec<String> = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{}: {}", Each.Check, Each.Detail))
		.collect();

	if Errors.is_empty() {
		return crate::Gate::Outcome::GateOutcomeRow::New(
			"ValidationHarnessCheck",
			Ok(()),
		);
	}

	let Total = Errors.len();

	let Shown: Vec<String> = Errors
		.into_iter()
		.take(8)
		.map(|Each| {
			let Clean = Each.replace(['\r', '\n'], " ");

			match Clean.char_indices().nth(240) {
				Some((Index, _)) => format!("{}…", &Clean[..Index]),

				None => Clean,
			}
		})
		.collect();

	crate::Gate::Outcome::GateOutcomeRow::New(
		"ValidationHarnessCheck",
		Err(format!("validate: {Total} problem(s): {}", Shown.join("; "))),
	)
}
