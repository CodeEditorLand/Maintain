//! # Scenario::Runner: execute one declarative scenario into a report
//!
//! ## Contract
//!
//! - `Context`: the run inputs shared by every step: the Land root, the neutral
//!   run root (`Target/scenario` unless `run_root` overrides it), the dry-run
//!   flag and the `--Scenario-Argument` overrides.
//! - `Run(Land_Root, Scenario, DryRun, Overrides) -> Result<Run_Result,
//!   String>`: resolves `Scenario` as a built-in identifier or a TOML file
//!   path, executes the declared steps in order through the typed `Action`
//!   switch, records every result and finalizes the report. A step failure
//!   never aborts the run; only an unknown or invalid scenario is an `Err`.
//! - Every step runs with its own `Instant` timer; a returned `Outcome` maps to
//!   `PASS`/`FAIL`/`SKIP`/`ERROR` and `Expect = "fail"` inverts `PASS` and
//!   `FAIL`; `Expect = "skip"` records `SKIP` without executing the action.
//! - Stateful resources created by steps (REPL/CDP connections, the launched
//!   packaged process, owned processes, named leases, staged extension fixtures
//!   and snapshots, workspace fixtures, Git fixtures) are cleaned up before the
//!   report is finalized, in reverse acquisition order: the owned process is
//!   stopped before its workspace is removed.
//! - `Artifacts`: structured artifacts steps recorded (for example
//!   `parity_report`), returned beside the report so the command can write
//!   them.
//! - Default probe endpoints come from `Common::Generated::Endpoint`:
//!   `WebView2CDP_DefaultPort` for `cdp_port` and
//!   `MountainDebugREPLProbe_DefaultPort` for `repl_port`;
//!   `--Scenario-Argument` overrides them.
//! - `MUST` route every side effect through `Scenario::Adapter`,
//!   `Scenario::Fixture`, `Scenario::Log` or `Scenario::ProductionParity`; the
//!   runner declares no socket, child process or report format of its own.
//!
//! ## Limits
//!
//! - `DryRun` suppresses every mutating or launching action with `SKIP`; pure
//!   plan and log steps still execute.
//! - One scenario runs sequentially on the calling thread.

/// One step outcome before the scenario expectation is applied.
struct Outcome {

	Status: Status,

	Detail: Option<String>,

	Error: Option<String>,
}

/// The inputs shared by every step of one run.
#[derive(Clone, Debug)]
pub struct Context {

	/// The Land repository root.
	pub Land_Root: PathBuf,

	/// The neutral in-repo run root holding scenario outputs
	/// (`Target/scenario` unless `run_root` overrides it).
	pub Run_Root: PathBuf,

	/// Whether mutating and launching actions are suppressed.
	pub DryRun: bool,

	/// `--Scenario-Argument` overrides.
	pub Overrides: BBTreeMap<String, String>,
}

impl Context {

	/// Builds a context for `Land_Root` and the given overrides.
	pub fn New(
		Land_Root: &Path,

		DryRun: bool,

		Overrides: BBTreeMap<String, String>,
	) -> Self {
		let Run_Root = Overrides
			.get("run_root")
			.map(PathBuf::from)
			.unwrap_or_else(|| Land_Root.join("Target").join("scenario"));

		Self { Land_Root: Land_Root.to_path_buf(), Run_Root, DryRun, Overrides }
	}

	/// The packaged app directory the plan inspects.
	pub fn Package_Directory(&self) -> PathBuf {
		self.Overrides
			.get("package_directory")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				self.Land_Root
					.join("built")
					.join(::Runtime::Host::Label::Fn())
					.join("Bundled")
					.join("Bundled")
					.join("debug-bundled")
			})
	}

	/// The user extension directory the plan reads.
	pub fn Extension_Source(&self) -> PathBuf {
		self.Overrides
			.get("extension_source")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				std::env::var("USERPROFILE")
					.or_else(|_| std::env::var("HOME"))
					.map(|Home| {
						Path::new(&Home).join(".fiddee").join("extensions")
					})
					.unwrap_or_else(|_| {
						PathBuf::from(".fiddee").join("extensions")
					})
			})
	}

	/// The runs root of the production-parity lane.
	pub fn Runs_Directory(&self) -> PathBuf {
		self.Overrides.get("runs_directory").map(PathBuf::from).unwrap_or_else(
			|| self.Run_Root.join("production-parity").join("runs"),
		)
	}

	/// The loopback host for REPL and CDP.
	pub fn Host(&self) -> String {
		self.Overrides
			.get("host")
			.cloned()
			.unwrap_or_else(|| String::from("127.0.0.1"))
	}

	/// One numeric port override with a default.
	pub fn Port(&self, Key: &str, Default: u16) -> u16 {
		self.Overrides
			.get(Key)
			.and_then(|Value| Value.parse::<u16>().ok())
			.unwrap_or(Default)
	}
}

/// Stateful resources one run acquires.
struct State {

	Generated_At: String,

	Scenario_ID: String,

	Environment: Option<BBTreeMap<String, String>>,

	Gate: Option<ProductionParity::Environment::Gate>,

	Package: Option<Value>,

	Extensions: Option<Value>,

	Planned_Run: Option<Value>,

	Located: Option<Log::Locate::Located>,

	Summary: Option<Log::Summary>,

	Repl: Option<Adapter::REPL::Client>,

	CDP: Option<Adapter::CDP::Client>,

	Launched: Option<Adapter::Packaged::Launched>,

	Owned: Vec<Adapter::Process::Owned>,

	Fixtures: Vec<Fixture::Workspace>,

	Git_Fixtures: Vec<Fixture::Git::Repository>,

	Git_Index: BBTreeMap<String, usize>,

	Leases: Vec<Fixture::Lease>,

	Extension_Root: Option<PathBuf>,

	Extension_Fixtures: Vec<Fixture::Extension::Staged>,

	Extension_Snapshots: Vec<Fixture::Extension::Snapshot_Guard>,

	Observations: BBTreeMap<String, Value>,

	Outcomes: Vec<Assertion::Outcome>,

	Log_Directory: Option<PathBuf>,

	Artifacts: BBTreeMap<String, Value>,
}

impl State {

	fn New(Generated_At: String, Scenario_ID: String) -> Self {
		Self {
			Generated_At,

			Scenario_ID,

			Environment: None,

			Gate: None,

			Package: None,

			Extensions: None,

			Planned_Run: None,

			Located: None,

			Summary: None,

			Repl: None,

			CDP: None,

			Launched: None,

			Owned: Vec::new(),

			Fixtures: Vec::new(),

			Git_Fixtures: Vec::new(),

			Git_Index: BBTreeMap::new(),

			Leases: Vec::new(),

			Extension_Root: None,

			Extension_Fixtures: Vec::new(),

			Extension_Snapshots: Vec::new(),

			Observations: BBTreeMap::new(),

			Outcomes: Vec::new(),

			Log_Directory: None,

			Artifacts: BBTreeMap::new(),
		}
	}

	/// Releases every resource in reverse acquisition order.
	fn Cleanup(&mut self) {
		if let Some(mut Client) = self.Repl.take() {
			Client.Close();
		}

		if let Some(mut Client) = self.CDP.take() {
			Client.Close();
		}

		if let Some(mut Launched) = self.Launched.take() {
			Launched.Terminate();
		}

		self.Owned.clear();

		self.Leases.clear();

		self.Extension_Fixtures.clear();

		self.Extension_Snapshots.clear();

		self.Fixtures.clear();

		self.Git_Fixtures.clear();
	}
}

/// One finished scenario run.
#[derive(Clone)]
pub struct Run_Result {

	/// The generic `land.scenario-runner.report/1` report.
	pub Report: Report::Report,

	/// Structured artifacts steps recorded.
	pub Artifacts: BBTreeMap<String, Value>,
}

/// Reads a step argument, then a context override.
fn Arg(Step: &Step, Context: &Context, Key: &str) -> Option<String> {

	Step.Argument(Key)
		.map(str::to_string)
		.or_else(|| Context.Overrides.get(Key).cloned())
}

/// Reads a step argument or a default.
fn Arg_Or(Step: &Step, Context: &Context, Key: &str, Default: &str) -> String {

	Arg(Step, Context, Key).unwrap_or_else(|| Default.to_string())
}

/// Reads a millisecond timeout argument or a default.
fn Millis(Step: &Step, Context: &Context, Key: &str, Default: u64) -> Duration {

	Duration::from_millis(
		Arg(Step, Context, Key)
			.and_then(|Value| Value.parse::<u64>().ok())
			.unwrap_or(Default),
	)
}

/// Splits a whitespace-separated argument string.
fn Split_Arguments(Text: &str) -> Vec<String> {

	Text.split_whitespace().map(str::to_string).collect()
}

fn Pass(Detail: String) -> Outcome {

	Outcome { Status: Status::Pass, Detail: Some(Detail), Error: None }
}

fn Fail(Detail: String) -> Outcome {

	Outcome { Status: Status::Fail, Detail: Some(Detail), Error: None }
}

fn Error(Text: String) -> Outcome {

	Outcome { Status: Status::Error, Detail: None, Error: Some(Text) }
}

fn Skip(Detail: String) -> Outcome {

	Outcome { Status: Status::Skip, Detail: Some(Detail), Error: None }
}

/// Parses `KEY=VALUE;KEY2=VALUE2` (semicolon or newline separated) into
/// explicit environment entries; a malformed entry is refused.
fn Parse_Environment(Text: &str) -> Result<Vec<(String, String)>, String> {

	let mut Entries: Vec<(String, String)> = Vec::new();

	for Part in Text.split(|Character| Character == ';' || Character == '\n') {
		let Trimmed = Part.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let Some((Key, Value)) = Trimmed.split_once('=') else {
			return Err(format!(
				"environment entry `{Trimmed}` must be KEY=VALUE"
			));
		};

		let Key = Key.trim();

		if Key.is_empty() {
			return Err(format!("environment entry `{Trimmed}` needs a key"));
		}

		Entries.push((Key.to_string(), Value.trim().to_string()));
	}

	Ok(Entries)
}

/// Splits a comma-separated path list for Git stage/unstage.
fn Parse_Paths(Text: &str) -> Vec<String> {

	Text.split(',')
		.map(str::trim)
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}

/// The staging root of a Rest test manifest (`<Target>/out/vs/land-test/manifest.json`).
pub fn Extension_Suite_Target_Root(Manifest:&Path) -> PathBuf {

	let Directory = Manifest.parent().unwrap_or_else(|| Path::new("."));

	Directory
		.parent()
		.and_then(|Vs| Vs.parent())
		.and_then(|Out| Out.parent())
		.unwrap_or(Directory)
		.to_path_buf()
}

/// The manifest `extensions.suites` launch rows, filtered by the requested
/// suite ids (all rows when `Selected` is empty).
pub fn Extension_Suite_Rows(
	Manifest:&Value,

	Selected:&[String],
) -> Result<Vec<Value>, String> {

	let Some(Suites) = Manifest
		.get("extensions")
		.and_then(|Extensions| Extensions.get("suites"))
		.and_then(Value::as_array)

	else {
		return Err(String::from(
			"manifest has no extensions.suites rows: stage the tree with a TestStage Rest binary (LandTestMode=1, LandTestRoots=all)",
		));
	};

	let mut Rows:Vec<Value> = Vec::new();

	for Suite in Suites {
		let ID = Suite.get("id").and_then(Value::as_str).unwrap_or("");

		if ID.is_empty() {
			return Err(String::from("manifest suite row has no id"));
		}

		if !Selected.is_empty() && !Selected.iter().any(|Each| Each.as_str() == ID)

		{
			continue;
		}

		Rows.push(Suite.clone());
	}

	if Rows.is_empty() {
		return Err(format!(
			"manifest has no suite row matching {}",

			Selected.join(", ")
		));
	}

	Ok(Rows)
}

/// Resolves one suite row's `launch` contract into the packaged app argv:
/// relative path flag values resolve against the staging root, a `temporary`
/// workspace appends the fresh `--Folder`, and the run-scoped
/// `--user-data-dir` isolates the profile.
pub fn Extension_Suite_Arguments(
	Row:&Value,

	Target_Root:&Path,

	Workspace:Option<&Path>,

	User_Data_Dir:Option<&Path>,
) -> Result<Vec<String>, String> {

	let ID = Row.get("id").and_then(Value::as_str).unwrap_or("");

	let Some(Launch) = Row.get("launch") else {
		return Err(format!(
			"suite {ID} has no launch contract: restage the tree so the manifest carries launch rows"
		));
	};

	let Some(Values) = Launch.get("arguments").and_then(Value::as_array)

	else {
		return Err(format!("suite {ID} launch contract has no arguments"));
	};

	let mut Arguments:Vec<String> = Vec::new();

	for Value in Values {
		let Some(Text) = Value.as_str() else {
			return Err(format!(
				"suite {ID} launch argument is not a string: {Value}"
			));
		};

		Arguments.push(Text.to_string());
	}

	let Path_Flags = [
		"--extensionDevelopmentPath",

		"--ExtensionTestsPath",

		"--Folder",

		"--Workspace",
	];

	let mut Index = 0usize;

	while Index + 1 < Arguments.len() {
		if Path_Flags.contains(&Arguments[Index].as_str()) {
			let Value = Arguments[Index + 1].clone();

			if !Path::new(&Value).is_absolute() {
				Arguments[Index + 1] =
					Target_Root.join(&Value).display().to_string();
			}

			Index += 2;
		} else {
			Index += 1;
		}
	}

	if Launch.get("workspaceKind").and_then(Value::as_str) == Some("temporary")

	{
		let Some(Workspace) = Workspace else {
			return Err(format!(
				"suite {ID} opens a temporary workspace: the runner must supply one"
			));
		};

		Arguments.push(String::from("--Folder"));

		Arguments.push(Workspace.display().to_string());
	}

	if let Some(User_Data_Dir) = User_Data_Dir {
		Arguments.push(String::from("--user-data-dir"));

		Arguments.push(User_Data_Dir.display().to_string());
	}

	Ok(Arguments)
}

/// Sanitizes one log file name component.
fn Sanitize_File_Name(Text: &str) -> String {

	let Clean: String = Text
		.chars()
		.map(|Character| {
			if Character.is_ascii_alphanumeric()

				|| Character == '-'
				|| Character == '_'
			{
				Character
			} else {
				'-'
			}
		})
		.collect();

	if Clean.is_empty() { String::from("scenario") } else { Clean }
}

/// Parses the optional `assertions` JSON argument of one step.
fn Assertions_Argument(
	Step: &Step,

	Context: &Context,
) -> Result<Option<Vec<Assertion::Assertion>>, String> {

	match Arg(Step, Context, "assertions") {
		Some(Text) if !Text.trim().is_empty() => {
			Assertion::Parse_List(&Text).map(Some)
		},

		_ => Ok(None),
	}
}

/// Writes one outcome document as pretty JSON with a trailing newline.
fn Write_Outcome(
	Outcome: &Assertion::Outcome,

	At: &Path,
) -> Result<(), String> {

	let mut Text = serde_json::to_string_pretty(Outcome)
		.map_err(|Error| format!("outcome JSON: {Error}"))?;

	Text.push('\n');

	Hosted::File::WriteAtomic::Fn(At, &Text)
}

/// Evaluates the typed rules, records the outcome and writes it when the step
/// names an `output` path. `Base_Matched` carries the legacy `expect`
/// verdict so a typed assertion can never turn a failed legacy expectation
/// into a pass.
fn Evaluate_Assertions(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Actual: &Value,

	Observation: Option<&str>,

	Rules: &[Assertion::Assertion],

	Base_Matched: bool,

	Detail: &str,
) -> Outcome {

	let Outcome = Assertion::Evaluate_Outcome(
		Actual,

		Rules,

		&State.Scenario_ID,

		&Step.ID,

		Observation,
	);

	let Assertions_Pass = Outcome.Summary.Failed == 0;

	let Combined = format!("{Detail}; {}", Assertion::Summary_Text(&Outcome));

	let Passed = Base_Matched && Assertions_Pass;

	State.Outcomes.push(Outcome.clone());

	if let Some(Output) =
		Arg(Step, Context, "output").filter(|Value| !Value.is_empty())

	{
		if let Err(Text) = Write_Outcome(&Outcome, Path::new(&Output)) {
			return Error(Text);
		}
	}

	if Passed { Pass(Combined) } else { Fail(Combined) }
}

/// Applies the optional typed assertions to one observation after the legacy
/// expectation already decided `Base_Matched`.
fn Apply_Assertions(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Actual: &Value,

	Observation: Option<&str>,

	Base_Matched: bool,

	Detail: &str,
) -> Outcome {

	match Assertions_Argument(Step, Context) {
		Ok(Some(Rules)) => {
			Evaluate_Assertions(
				Step,

				Context,

				State,

				Actual,

				Observation,

				&Rules,

				Base_Matched,

				Detail,
			)
		},

		Ok(None) => {
			if Base_Matched {
				Pass(Detail.to_string())
			} else {
				Fail(Detail.to_string())
			}
		},

		Err(Text) => Error(Text),
	}
}

/// Whether a JSON value is truthy for observer readiness polling.
fn Is_Ready(Value: &Value) -> bool {

	match Value {
		Value::Null => false,

		Value::Bool(Flag) => *Flag,

		Value::Number(Number) => {
			Number.as_f64().map(|Value| Value != 0.0).unwrap_or(false)
		},

		Value::String(Text) => !Text.is_empty(),

		Value::Array(Items) => !Items.is_empty(),

		Value::Object(Map) => !Map.is_empty(),
	}
}

/// The run-scoped log directory under `<run-root>/scenario-runs/`, created on
/// first use.
fn Log_Directory(
	State: &mut State,

	Context: &Context,
) -> Result<PathBuf, String> {

	if let Some(Directory) = &State.Log_Directory {
		return Ok(Directory.clone());
	}

	let Directory = Context.Run_Root.join("scenario-runs").join(format!(
		"run-{}",

		ProductionParity::Timestamp_For_File(&State.Generated_At)
	));

	std::fs::create_dir_all(&Directory).map_err(|Error| {
		format!("scenario log directory {}: {Error}", Directory.display())
	})?;

	State.Log_Directory = Some(Directory.clone());

	Ok(Directory)
}

/// Resolves one run-scoped log file path: an explicit `Key` argument (absolute
/// or relative to the log directory) or `<directory>/<prefix>.<suffix>`.
fn Log_Path(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Key: &str,

	Prefix: &str,

	Suffix: &str,
) -> Result<PathBuf, String> {

	let Directory = Log_Directory(State, Context)?;

	match Arg(Step, Context, Key).filter(|Value| !Value.is_empty()) {
		Some(Text) => {
			let Candidate = PathBuf::from(&Text);

			if Candidate.is_absolute() {
				Ok(Candidate)
			} else {
				Ok(Directory.join(Candidate))
			}
		},

		None => {
			Ok(Directory
				.join(format!("{}.{Suffix}", Sanitize_File_Name(Prefix))))
		},
	}
}

/// Looks up a named Git fixture.
fn Git_Fixture<'a>(
	State: &'a State,

	Name: &str,
) -> Result<&'a Fixture::Git::Repository, String> {

	let Index = State
		.Git_Index
		.get(Name)
		.copied()
		.ok_or_else(|| format!("unknown git fixture `{Name}`"))?;

	State
		.Git_Fixtures
		.get(Index)
		.ok_or_else(|| format!("unknown git fixture `{Name}`"))
}

/// Observes one named Git fixture, stores the observation and applies the
/// optional typed assertions. `ready_when = "assertions"` polls the fixture
/// until every typed assertion passes or `ready_timeout_ms` expires.
fn Git_After_Action(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Name: &str,
) -> Outcome {

	let Observation_Name = Arg_Or(Step, Context, "observation", Name);

	let Poll =
		Arg(Step, Context, "ready_when").as_deref() == Some("assertions");

	let Rules = match Assertions_Argument(Step, Context) {
		Ok(Rules) => Rules,

		Err(Text) => return Error(Text),
	};

	if Poll && Rules.is_none() {
		return Error(format!(
			"step {} git-observe ready_when=assertions needs an assertions argument",

			Step.ID
		));
	}

	let Scenario_ID = State.Scenario_ID.clone();

	let Deadline =
		Instant::now() + Millis(Step, Context, "ready_timeout_ms", 10000);

	let Observation = loop {
		let Current = match Git_Fixture(State, Name) {
			Ok(Repository) => {
				match Repository.Observe() {
					Ok(Observation) => Observation,

					Err(Text) => return Error(Text),
				}
			},

			Err(Text) => return Error(Text),
		};

		if !Poll {
			break Current;
		}

		if let Some(Rules) = &Rules {
			let Outcome = Assertion::Evaluate_Outcome(
				&Current,

				Rules,

				&Scenario_ID,

				&Step.ID,

				Some(&Observation_Name),
			);

			if Outcome.Summary.Failed == 0 {
				break Current;
			}
		}

		if Instant::now() >= Deadline {
			break Current;
		}

		std::thread::sleep(Duration::from_millis(200));
	};

	State.Observations.insert(Observation_Name.clone(), Observation.clone());

	let Detail = Truncate_Text(&Observation.to_string(), 600);

	Apply_Assertions(
		Step,

		Context,

		State,

		&Observation,

		Some(&Observation_Name),

		true,

		&Detail,
	)
}

/// The planned run directory derived from the report timestamp.
fn Run_Directory(State: &State, Context: &Context) -> PathBuf {

	Context.Runs_Directory().join(format!(
		"plan-{}",

		ProductionParity::Timestamp_For_File(&State.Generated_At)
	))
}

/// Runs the log locate step and stores its artifacts.
fn Locate_Log(
	Step: &Step,

	Context: &Context,

	State: &mut State,
) -> Result<Log::Summary, String> {

	let Options = Log::Locate::Options {
		Explicit_Path: Arg(Step, Context, "explicit_path").map(PathBuf::from),

		Logs_Directory: Arg(Step, Context, "logs_directory").map(PathBuf::from),
	};

	let Environment = Log::Locate::Environment::Current();

	let Located = Log::Locate::Fn(&Options, &Environment);

	let Summary = Log::Summarize(&Located);

	State.Located = Some(Located);

	State.Summary = Some(Summary.clone());

	Ok(Summary)
}

/// Executes one typed action.
fn Execute(Step: &Step, Context: &Context, State: &mut State) -> Outcome {

	match Step.Action {
		Action::Note => Pass(Arg_Or(Step, Context, "text", "")),

		Action::AssertEqual => {
			let Left = Arg_Or(Step, Context, "left", "");

			let Right = Arg_Or(Step, Context, "right", "");

			if Left == Right {
				Pass(format!("equal: {Left}"))
			} else {
				Fail(format!("left `{Left}` != right `{Right}`"))
			}
		},

		Action::Assert => {
			let Actual = match Arg(Step, Context, "actual") {
				Some(Text) => {
					match serde_json::from_str::<Value>(&Text) {
						Ok(Value) => Value,

						Err(Parse_Error) => {
							return Error(format!(
								"assert actual JSON: {Parse_Error}"
							));
						},
					}
				},

				None => {
					match Arg(Step, Context, "observation")
						.and_then(|Name| State.Observations.get(&Name).cloned())

					{
						Some(Value) => Value,

						None => {
							return Error(String::from(
								"assert needs actual JSON or a captured observation",
							));
						},
					}
				},
			};

			let Observation = Arg(Step, Context, "observation");

			match Assertions_Argument(Step, Context) {
				Ok(Some(Rules)) => {
					Evaluate_Assertions(
						Step,

						Context,

						State,

						&Actual,

						Observation.as_deref(),

						&Rules,

						true,

						"assert",
					)
				},

				Ok(None) => {
					Error(format!(
						"step {} action assert needs an assertions argument",

						Step.ID
					))
				},

				Err(Text) => Error(Text),
			}
		},

		Action::ConformanceAssert => {
			let Invariants = match Arg(Step, Context, "invariants") {
				Some(Text) if !Text.trim().is_empty() => {
					match Conformance::Parse_List(&Text) {
						Ok(Rules) => Rules,

						Err(Error_Text) => return Error(Error_Text),
					}
				},

				_ => {
					return Error(format!(
						"step {} action conformance-assert needs an invariants argument",

						Step.ID
					));
				},
			};

			let mut Observations = State.Observations.clone();

			if let Some(Text) = Arg(Step, Context, "actual") {
				match serde_json::from_str::<Value>(&Text) {
					Ok(Value) => {
						Observations.insert(String::from("actual"), Value);
					},

					Err(Parse_Error) => {
						return Error(format!(
							"conformance-assert actual JSON: {Parse_Error}"
						));
					},
				}
			}

			let Outcome = Conformance::Evaluate_Outcome(
				&Observations,

				&Invariants,

				&State.Scenario_ID,

				&Step.ID,
			);

			let Passed = Outcome.Summary.Failed == 0;

			let Detail = Conformance::Summary_Text(&Outcome);

			State.Outcomes.push(Outcome.clone());

			if let Some(Output) =
				Arg(Step, Context, "output").filter(|Value| !Value.is_empty())

			{
				if let Err(Error_Text) =
					Write_Outcome(&Outcome, Path::new(&Output))

				{
					return Error(Error_Text);
				}
			}

			if Passed { Pass(Detail) } else { Fail(Detail) }
		},

		Action::Observe => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: observer evaluation suppressed",
				));
			}

			let Observer_Name = Arg_Or(Step, Context, "observer", "");

			let Some(Expression) = Observer::Expression(&Observer_Name) else {
				return Error(format!(
					"unknown observer `{Observer_Name}`; observers: {}",

					Observer::Identifiers().join(", ")
				));
			};

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					Arg(Step, Context, "port")
						.and_then(|Value| Value.parse::<u16>().ok())
						.unwrap_or(Context.Port(
							"cdp_port",

							Endpoint::WebView2CDP_DefaultPort,
						)),

					&Host,

					Duration::from_millis(15000),

					Duration::from_millis(20000),

					2000,

					false,
				) {
					Ok(Client) => State.CDP = Some(Client),

					Err(Error_Text) => return Error(Error_Text),
				}
			}

			let Timeout = Millis(Step, Context, "timeout_ms", 20000);

			let Ready_When = Arg(Step, Context, "ready_when");

			let Poll_Assertions = Ready_When.as_deref() == Some("assertions");

			let Ready_Path = Arg(Step, Context, "ready_path").or_else(|| {
				match Ready_When.as_deref() {
					Some(Value) if Value != "assertions" => {
						Some(Value.to_string())
					},

					_ => None,
				}
			});

			let Rules = match Assertions_Argument(Step, Context) {
				Ok(Rules) => Rules,

				Err(Text) => return Error(Text),
			};

			if Poll_Assertions && Rules.is_none() {
				return Error(format!(
					"step {} observe ready_when=assertions needs an assertions argument",

					Step.ID
				));
			}

			let Ready_Timeout =
				Millis(Step, Context, "ready_timeout_ms", 20000);

			let Deadline = Instant::now() + Ready_Timeout;

			let Name = Arg_Or(Step, Context, "name", &Step.ID);

			let mut Last: Value;

			let mut Ready = Ready_Path.is_none() && !Poll_Assertions;

			loop {
				let Some(Client) = State.CDP.as_mut() else {
					return Error(String::from("CDP client unavailable"));
				};

				match Client.Evaluate(Expression, Timeout) {
					Ok(Evaluation) => {
						if !Evaluation.OK {
							return Error(format!(
								"observer `{Observer_Name}` failed: {}",

								Evaluation
									.Error
									.as_deref()
									.unwrap_or("evaluation failed")
							));
						}

						Last = Evaluation.Value;
					},

					Err(Error_Text) => return Error(Error_Text),
				}

				if let Some(Path_Text) = &Ready_Path {
					if Assertion::Resolve_Path(&Last, Path_Text)
						.as_ref()
						.map(Is_Ready)
						.unwrap_or(false)

					{
						Ready = true;

						break;
					}
				} else if Poll_Assertions {
					if let Some(Rules) = &Rules {
						if Assertion::Evaluate_Outcome(
							&Last,

							Rules,

							&State.Scenario_ID,

							&Step.ID,

							Some(&Name),
						)
						.Summary
						.Failed
							== 0
						{
							Ready = true;

							break;
						}
					}
				} else {
					Ready = true;

					break;
				}

				if Instant::now() >= Deadline {
					break;
				}

				std::thread::sleep(Duration::from_millis(300));
			}

			State.Observations.insert(Name.clone(), Last.clone());

			let Detail = Truncate_Text(&Last.to_string(), 600);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Last,

				Some(&Name),

				Ready,

				&Detail,
			)
		},

		Action::ReplRequest => {
			if Context.DryRun {
				return Skip(String::from("dry run: REPL request suppressed"));
			}

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			if State.Repl.is_none() {
				let mut Client = Adapter::REPL::Client::New(
					&Host,

					Arg(Step, Context, "port")
						.and_then(|Value| Value.parse::<u16>().ok())
						.unwrap_or(Context.Port(
							"repl_port",

							Endpoint::MountainDebugREPLProbe_DefaultPort,
						)),
				);

				if let Err(Error_Text) =
					Client.Connect(Duration::from_millis(5000))

				{
					return Error(Error_Text);
				}

				State.Repl = Some(Client);
			}

			let Payload = Arg_Or(Step, Context, "payload", "state");

			let Expect = Arg(Step, Context, "expect");

			let Timeout = Millis(Step, Context, "timeout_ms", 45000);

			let Reply = {
				let Some(Client) = State.Repl.as_mut() else {
					return Error(String::from("REPL client unavailable"));
				};

				Client.Request_Text(&Payload, Timeout)
			};

			match Reply {
				Ok(Reply) => {
					let Matched = Reply.OK
						&& Expect
							.as_deref()
							.map(|Value| Reply.Raw.contains(Value))
							.unwrap_or(true);

					let Detail = format!(
						"ok={} elapsedMilliseconds={} raw={}",

						Reply.OK,

						Reply.Elapsed_Milliseconds,

						Truncate_Text(&Reply.Raw, 300)
					);

					let Observation = serde_json::json!({
						"elapsedMilliseconds": Reply.Elapsed_Milliseconds,
						"error": &Reply.Error,
						"ok": Reply.OK,
						"raw": &Reply.Raw,
						"value": &Reply.Value,
					});

					let Name = Arg_Or(Step, Context, "name", &Step.ID);

					State
						.Observations
						.insert(Name.clone(), Observation.clone());

					Apply_Assertions(
						Step,

						Context,

						State,

						&Observation,

						Some(&Name),

						Matched,

						&Detail,
					)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::ReplEvaluate => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: REPL evaluation suppressed",
				));
			}

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			if State.Repl.is_none() {
				let mut Client = Adapter::REPL::Client::New(
					&Host,

					Arg(Step, Context, "port")
						.and_then(|Value| Value.parse::<u16>().ok())
						.unwrap_or(Context.Port(
							"repl_port",

							Endpoint::MountainDebugREPLProbe_DefaultPort,
						)),
				);

				if let Err(Error_Text) =
					Client.Connect(Duration::from_millis(5000))

				{
					return Error(Error_Text);
				}

				State.Repl = Some(Client);
			}

			let JavaScript = Arg_Or(Step, Context, "javascript", "");

			let Expect = Arg(Step, Context, "expect");

			let Timeout = Millis(Step, Context, "timeout_ms", 30000);

			let Reply = {
				let Some(Client) = State.Repl.as_mut() else {
					return Error(String::from("REPL client unavailable"));
				};

				Client.Evaluate(&JavaScript, Timeout)
			};

			match Reply {
				Ok(Reply) => {
					let Value_Text = Reply
						.Value
						.as_ref()
						.map(|Value| Value.to_string())
						.unwrap_or_default();

					let Matched = Reply.OK
						&& Expect
							.as_deref()
							.map(|Expected| Value_Text.contains(Expected))
							.unwrap_or(true);

					let Detail = format!(
						"ok={} value={}",

						Reply.OK,

						Truncate_Text(&Value_Text, 300)
					);

					let Observation = serde_json::json!({
						"error": &Reply.Error,
						"ok": Reply.OK,
						"raw": &Reply.Raw,
						"value": &Reply.Value,
					});

					let Name = Arg_Or(Step, Context, "name", &Step.ID);

					State
						.Observations
						.insert(Name.clone(), Observation.clone());

					Apply_Assertions(
						Step,

						Context,

						State,

						&Observation,

						Some(&Name),

						Matched,

						&Detail,
					)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::CDPEvaluate => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: CDP evaluation suppressed",
				));
			}

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					Arg(Step, Context, "port")
						.and_then(|Value| Value.parse::<u16>().ok())
						.unwrap_or(Context.Port(
							"cdp_port",

							Endpoint::WebView2CDP_DefaultPort,
						)),

					&Host,

					Duration::from_millis(15000),

					Duration::from_millis(20000),

					2000,

					false,
				) {
					Ok(Client) => State.CDP = Some(Client),

					Err(Error_Text) => return Error(Error_Text),
				}
			}

			let Expression =
				Arg_Or(Step, Context, "expression", "document.title");

			let Expect = Arg(Step, Context, "expect");

			let Timeout = Millis(Step, Context, "timeout_ms", 20000);

			let Evaluation = {
				let Some(Client) = State.CDP.as_mut() else {
					return Error(String::from("CDP client unavailable"));
				};

				Client.Evaluate(&Expression, Timeout)
			};

			match Evaluation {
				Ok(Evaluation) => {
					let Value_Text = Evaluation.Value.to_string();

					let Matched = Evaluation.OK
						&& Expect
							.as_deref()
							.map(|Expected| Value_Text.contains(Expected))
							.unwrap_or(true);

					let Detail = if Evaluation.OK {
						format!(
							"value={} type={}",

							Truncate_Text(&Value_Text, 300),

							Evaluation.Type.as_deref().unwrap_or("unknown")
						)
					} else {
						format!(
							"error={}",

							Evaluation
								.Error
								.as_deref()
								.unwrap_or("evaluation failed")
						)
					};

					let Observation = serde_json::json!({
						"error": &Evaluation.Error,
						"ok": Evaluation.OK,
						"type": &Evaluation.Type,
						"value": &Evaluation.Value,
					});

					let Name = Arg_Or(Step, Context, "name", &Step.ID);

					State
						.Observations
						.insert(Name.clone(), Observation.clone());

					Apply_Assertions(
						Step,

						Context,

						State,

						&Observation,

						Some(&Name),

						Matched,

						&Detail,
					)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::WorkbenchCommand => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: workbench command suppressed",
				));
			}

			let Command = Arg_Or(Step, Context, "command", "");

			if Command.is_empty() {
				return Error(String::from(
					"workbench-command needs a command",
				));
			}

			let Name = Arg_Or(Step, Context, "name", &Step.ID);

			let Timeout = Millis(Step, Context, "timeout_ms", 30000);

			let mut Arguments: Vec<Value> = match Arg(Step, Context, "args") {
				Some(Text) if !Text.trim().is_empty() => {
					match serde_json::from_str::<Value>(&Text) {
						Ok(Value::Array(Items)) => Items,

						Ok(Other) => vec![Other],

						Err(Parse_Error) => {
							return Error(format!(
								"workbench-command args JSON: {Parse_Error}"
							));
						},
					}
				},

				_ => Vec::new(),
			};

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			let REPL_Port = Context.Port(
				"repl_port",

				Endpoint::MountainDebugREPLProbe_DefaultPort,
			);

			let CDP_Port =
				Context.Port("cdp_port", Endpoint::WebView2CDP_DefaultPort);

			if let Some(Relative) = Arg(Step, Context, "workspace_file") {
				let Root = if let Some(Launched) = State.Launched.as_ref() {
					Launched.Workspace.clone()
				} else if let Some(Workspace) = State.Fixtures.last() {
					Workspace.Path().to_path_buf()
				} else if let Some(Repository) = State.Git_Fixtures.last() {
					Repository.Path().to_path_buf()
				} else {
					return Error(String::from(
						"workbench-command workspace_file needs a launched workspace or fixture",
					));
				};

				let Full = Root.join(&Relative);

				let Text = Full.display().to_string().replace('\\', "/");

				Arguments.push(Value::String(format!("file:///{Text}")));
			}

			let SCM_Path = Arg(Step, Context, "scm_path");

			let mut Observation = Value::Null;

			let mut Executed = false;

			let mut Last_Error =
				String::from("no adapter executed the command");

			if let Some(Path_Text) = &SCM_Path {
				let Script =
					SCM_Command_Script(&Command, &Arguments, Path_Text);

				let mut Answered = false;

				if State.Repl.is_none() {
					let mut Client =
						Adapter::REPL::Client::New(&Host, REPL_Port);

					if Client.Connect(Duration::from_millis(5000)).is_ok() {
						State.Repl = Some(Client);
					}
				}

				if let Some(Client) = State.Repl.as_mut() {
					match Client.Evaluate(&Script, Timeout) {
						Ok(Reply) if Reply.OK => {
							Answered = true;

							let Value = Reply.Value.unwrap_or(Value::Null);

							if Value.get("ok").and_then(Value::as_bool)

								== Some(true)

							{
								Observation = serde_json::json!({
									"command": Command,
									"expectMatched": true,
									"ok": true,
									"resourcePath": Path_Text,
									"scmResourceFound": Value.get("resourceFound").cloned().unwrap_or(Value::Bool(true)),
									"value": Value.get("value").cloned().unwrap_or(Value::Null),
									"via": "repl-eval",
								});

								Executed = true;
							} else {
								Last_Error = Value
									.get("error")
									.and_then(Value::as_str)
									.unwrap_or("SCM command failed")
									.to_string();
							}
						},

						Ok(Reply) => {
							Answered = true;

							Last_Error = Reply
								.Error
								.map(|Error| Error.to_string())
								.unwrap_or_else(|| {
									String::from(
										"SCM command evaluation failed",
									)
								});
						},

						Err(Text) => Last_Error = Text,
					}
				}

				if !Executed && !Answered {
					if State.CDP.is_none() {
						match Adapter::CDP::Client::Connect(
							CDP_Port,

							&Host,

							Duration::from_millis(15000),

							Duration::from_millis(20000),

							2000,

							false,
						) {
							Ok(Client) => State.CDP = Some(Client),

							Err(Text) => Last_Error = Text,
						}
					}

					if let Some(Client) = State.CDP.as_mut() {
						match Client.Evaluate(&Script, Timeout) {
							Ok(Evaluation) if Evaluation.OK => {
								let Value = Evaluation.Value;

								if Value.get("ok").and_then(Value::as_bool)

									== Some(true)

								{
									Observation = serde_json::json!({
										"command": Command,
										"expectMatched": true,
										"ok": true,
										"resourcePath": Path_Text,
										"scmResourceFound": Value.get("resourceFound").cloned().unwrap_or(Value::Bool(true)),
										"value": Value.get("value").cloned().unwrap_or(Value::Null),
										"via": "cdp-eval",
									});

									Executed = true;
								} else {
									Last_Error = Value
										.get("error")
										.and_then(Value::as_str)
										.unwrap_or("SCM command failed")
										.to_string();
								}
							},

							Ok(Evaluation) => {
								Last_Error =
									Evaluation.Error.unwrap_or_else(|| {
										String::from(
											"SCM command evaluation failed",
										)
									});
							},

							Err(Text) => Last_Error = Text,
						}
					}
				}
			} else {
				let mut REPL_Answered = false;

				if State.Repl.is_none() {
					let mut Client =
						Adapter::REPL::Client::New(&Host, REPL_Port);

					if Client.Connect(Duration::from_millis(5000)).is_ok() {
						State.Repl = Some(Client);
					}
				}

				if let Some(Client) = State.Repl.as_mut() {
					match Client
						.Invoke_Workbench_Command(&Command, &Arguments, Timeout)

					{
						Ok(Reply) => {
							REPL_Answered = true;

							if Reply.OK {
								let Value_Text = Reply
									.Value
									.as_ref()
									.map(|Item| Item.to_string())
									.unwrap_or_default();

								let Matched = Arg(Step, Context, "expect")
									.map(|Expected| {
										Value_Text.contains(&Expected)
									})
									.unwrap_or(true);

								Observation = serde_json::json!({
									"command": Command,
									"error": &Reply.Error,
									"expectMatched": Matched,
									"note": &Reply.Note,
									"ok": true,
									"raw": &Reply.Raw,
									"serialized": &Reply.Serialized,
									"value": &Reply.Value,
									"via": "repl",
								});

								Executed = true;
							} else {
								Last_Error = Reply
									.Error
									.map(|Error| Error.to_string())
									.unwrap_or_else(|| {
										String::from("workbench command failed")
									});
							}
						},

						Err(Text) => Last_Error = Text,
					}
				}

				if !Executed && !REPL_Answered {
					if State.CDP.is_none() {
						match Adapter::CDP::Client::Connect(
							CDP_Port,

							&Host,

							Duration::from_millis(15000),

							Duration::from_millis(20000),

							2000,

							false,
						) {
							Ok(Client) => State.CDP = Some(Client),

							Err(Text) => Last_Error = Text,
						}
					}

					if let Some(Client) = State.CDP.as_mut() {
						let Script =
							Workbench_Command_Script(&Command, &Arguments);

						match Client.Evaluate(&Script, Timeout) {
							Ok(Evaluation) if Evaluation.OK => {
								let Value = Evaluation.Value;

								if Value.get("ok").and_then(Value::as_bool)

									== Some(true)

								{
									let Result_Value = Value
										.get("value")
										.cloned()
										.unwrap_or(Value::Null);

									let Value_Text = Result_Value.to_string();

									let Matched = Arg(Step, Context, "expect")
										.map(|Expected| {
											Value_Text.contains(&Expected)
										})
										.unwrap_or(true);

									Observation = serde_json::json!({
										"command": Command,
										"error": Value.get("error"),
										"expectMatched": Matched,
										"ok": true,
										"value": Result_Value,
										"via": "cdp",
									});

									Executed = true;
								} else {
									Last_Error = Value
										.get("error")
										.and_then(Value::as_str)
										.unwrap_or("workbench command failed")
										.to_string();
								}
							},

							Ok(Evaluation) => {
								Last_Error =
									Evaluation.Error.unwrap_or_else(|| {
										String::from(
											"workbench command evaluation failed",
										)
									});
							},

							Err(Text) => Last_Error = Text,
						}
					}
				}
			}

			if !Executed {
				return Error(format!(
					"workbench-command `{Command}` failed: {Last_Error}"
				));
			}

			State.Observations.insert(Name.clone(), Observation.clone());

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			let Matched = Observation
				.get("expectMatched")
				.and_then(Value::as_bool)
				.unwrap_or(true);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Observation,

				Some(&Name),

				Matched,

				&Detail,
			)
		},

		Action::HTTPGet => {
			if Context.DryRun {
				return Skip(String::from("dry run: HTTP fetch suppressed"));
			}

			let URL = Arg_Or(Step, Context, "url", "");

			if URL.is_empty() {
				return Error(String::from("http-get needs a url argument"));
			}

			let Timeout = Millis(Step, Context, "timeout_ms", 5000);

			let Expected: u16 = Arg_Or(Step, Context, "expect_status", "200")
				.parse()
				.unwrap_or(200);

			let Sample = Arg(Step, Context, "sample_bytes")
				.and_then(|Value| Value.parse::<usize>().ok())
				.unwrap_or(300);

			match Adapter::HTTP::Fetch(&URL, Timeout) {
				Ok(Fetched) => {
					let Detail = format!(
						"status={} body={}",

						Fetched.Status,

						Truncate_Text(&Fetched.Body, Sample)
					);

					let Observation = serde_json::json!({
						"body": &Fetched.Body,
						"json": &Fetched.JSON,
						"ok": Fetched.OK,
						"status": Fetched.Status,
					});

					let Name = Arg_Or(Step, Context, "name", &Step.ID);

					State
						.Observations
						.insert(Name.clone(), Observation.clone());

					Apply_Assertions(
						Step,

						Context,

						State,

						&Observation,

						Some(&Name),

						Fetched.Status == Expected,

						&Detail,
					)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::LogLocate => {
			match Locate_Log(Step, Context, State) {
				Ok(Summary) => {
					Pass(
						serde_json::to_string(&Summary)
							.unwrap_or_else(|_| String::from("{}")),
					)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::LogAnalyze => {
			let Summary = if let Some(Summary) = State.Summary.clone() {
				Summary
			} else {
				match Locate_Log(Step, Context, State) {
					Ok(Summary) => Summary,

					Err(Error_Text) => return Error(Error_Text),
				}
			};

			let mut Mismatches: Vec<String> = Vec::new();

			let Expect_Present =
				Arg_Or(Step, Context, "expect_present", "true");

			if Expect_Present == "true" && !Summary.Present {
				Mismatches.push(String::from("expected a present log"));
			}

			if Expect_Present == "false" && Summary.Present {
				Mismatches.push(String::from("expected no log"));
			}

			let Compare =
				|Key: &str, Actual: usize, Mismatches: &mut Vec<String>| {
					if let Some(Expected) = Arg(Step, Context, Key) {
						if Expected.parse::<usize>().ok() != Some(Actual) {
							Mismatches.push(format!(
								"{Key}: expected {Expected}, found {Actual}"
							));
						}
					}
				};

			Compare(
				"expect_error_lines",

				Summary.Error_Line_Count,

				&mut Mismatches,
			);

			Compare(
				"expect_failed_activations",

				Summary.Failed_Activation_Count,

				&mut Mismatches,
			);

			Compare(
				"expect_git_errors",

				Summary.Git_Error_Line_Count,

				&mut Mismatches,
			);

			let Detail = serde_json::to_string(&Summary)
				.unwrap_or_else(|_| String::from("{}"));

			let Summary_Value =
				serde_json::to_value(&Summary).unwrap_or(Value::Null);

			let Name = Arg_Or(Step, Context, "name", &Step.ID);

			State.Observations.insert(Name.clone(), Summary_Value.clone());

			let Base = Mismatches.is_empty();

			let Detail = if Base {
				Detail
			} else {
				format!("{}; {Detail}", Mismatches.join("; "))
			};

			Apply_Assertions(
				Step,

				Context,

				State,

				&Summary_Value,

				Some(&Name),

				Base,

				&Detail,
			)
		},

		Action::ProcessRun => {
			if Context.DryRun {
				return Skip(String::from("dry run: command suppressed"));
			}

			let Program = Arg_Or(Step, Context, "program", "");

			if Program.is_empty() {
				return Error(String::from("process-run needs a program"));
			}

			let Arguments =
				Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

			let Working =
				Arg(Step, Context, "working_directory").map(PathBuf::from);

			let Timeout = Arg(Step, Context, "timeout_ms")
				.and_then(|Value| Value.parse::<u64>().ok())
				.map(Duration::from_millis);

			let Expected: Option<i32> =
				Arg_Or(Step, Context, "expect_code", "0").parse().ok();

			let Environment = match Parse_Environment(&Arg_Or(
				Step,

				Context,

				"environment",

				"",
			)) {
				Ok(Entries) => Entries,

				Err(Text) => return Error(Text),
			};

			match Adapter::Process::Run(
				Path::new(&Program),

				&Arguments,

				Working.as_deref(),

				&Environment,

				Timeout,
			) {
				Ok(Completed) => {
					let Stdout_Log = match Log_Path(
						Step,

						Context,

						State,

						"stdout_log",

						&Step.ID,

						"stdout.log",
					) {
						Ok(Path_Buf) => Path_Buf,

						Err(Text) => return Error(Text),
					};

					let Stderr_Log = match Log_Path(
						Step,

						Context,

						State,

						"stderr_log",

						&Step.ID,

						"stderr.log",
					) {
						Ok(Path_Buf) => Path_Buf,

						Err(Text) => return Error(Text),
					};

					if let Err(Text) =
						std::fs::write(&Stdout_Log, &Completed.Stdout)

					{
						return Error(format!(
							"stdout log {}: {Text}",

							Stdout_Log.display()
						));
					}

					if let Err(Text) =
						std::fs::write(&Stderr_Log, &Completed.Stderr)

					{
						return Error(format!(
							"stderr log {}: {Text}",

							Stderr_Log.display()
						));
					}

					let Detail = format!(
						"status={} exitCode={} stdout={} stderr={} stdoutLog={} stderrLog={}",

						Completed.Status,

						Completed
							.Exit_Code
							.map(|Code| Code.to_string())
							.unwrap_or_else(|| String::from("none")),

						Truncate_Text(&Completed.Stdout, 300),

						Truncate_Text(&Completed.Stderr, 300),

						Stdout_Log.display(),

						Stderr_Log.display()
					);

					if Completed.Exit_Code == Expected {
						Pass(Detail)
					} else {
						Fail(Detail)
					}
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::ProcessLaunch => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: process launch suppressed",
				));
			}

			let Program = Arg_Or(Step, Context, "program", "");

			if Program.is_empty() {
				return Error(String::from("process-launch needs a program"));
			}

			let Name = Arg_Or(Step, Context, "name", "scenario-process");

			let Arguments =
				Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

			let Working =
				Arg(Step, Context, "working_directory").map(PathBuf::from);

			let Grace = Millis(Step, Context, "timeout_ms", 250);

			let Environment = match Parse_Environment(&Arg_Or(
				Step,

				Context,

				"environment",

				"",
			)) {
				Ok(Entries) => Entries,

				Err(Text) => return Error(Text),
			};

			let Stdout_Log = match Log_Path(
				Step,

				Context,

				State,

				"stdout_log",

				&Name,

				"stdout.log",
			) {
				Ok(Path_Buf) => Path_Buf,

				Err(Text) => return Error(Text),
			};

			let Stderr_Log = match Log_Path(
				Step,

				Context,

				State,

				"stderr_log",

				&Name,

				"stderr.log",
			) {
				Ok(Path_Buf) => Path_Buf,

				Err(Text) => return Error(Text),
			};

			match Adapter::Process::Owned::Spawn(
				&Name,

				Path::new(&Program),

				&Arguments,

				Working.as_deref(),

				&Environment,

				Some(Stdout_Log.as_path()),

				Some(Stderr_Log.as_path()),

				Grace,
			) {
				Ok(Owned) => {
					let Detail = format!(
						"name={Name} pid={} stdoutLog={} stderrLog={}",

						Owned.PID(),

						Stdout_Log.display(),

						Stderr_Log.display()
					);

					State.Owned.push(Owned);

					Pass(Detail)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::PackagedLaunch => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: packaged launch suppressed",
				));
			}

			let Some(Directory) = Arg(Step, Context, "package_directory")

			else {
				return Error(String::from(
					"packaged-launch needs an explicit package_directory (--Scenario-Argument package_directory=...)",
				));
			};

			let Name = Arg_Or(Step, Context, "name", "packaged-mountain");

			let Arguments =
				Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

			let Workspace = if let Some(Text) = Arg(Step, Context, "workspace")

			{
				PathBuf::from(Text)
			} else if let Some(Fixture_Name) = Arg(Step, Context, "fixture") {
				match Git_Fixture(State, &Fixture_Name) {
					Ok(Repository) => Repository.Path().to_path_buf(),

					Err(Text) => return Error(Text),
				}
			} else if let Some(Workspace) = State.Fixtures.last() {
				Workspace.Path().to_path_buf()
			} else if let Some(Repository) = State.Git_Fixtures.last() {
				Repository.Path().to_path_buf()
			} else {
				let Default_Root = Run_Directory(State, Context);

				match Fixture::Workspace::Create_With(
					&Default_Root,

					&Fixture::Options::New("workspace"),
				) {
					Ok(Workspace) => {
						let Path = Workspace.Path().to_path_buf();

						State.Fixtures.push(Workspace);

						Path
					},

					Err(Text) => return Error(Text),
				}
			};

			let Extension_Root = Arg(Step, Context, "extension_root")
				.map(PathBuf::from)
				.or_else(|| State.Extension_Root.clone());

			let Extension_Mode = Arg_Or(
				Step,

				Context,

				"extension_mode",

				if Extension_Root.is_some() { "snapshot" } else { "live" },
			);

			if Extension_Mode == "snapshot" && Extension_Root.is_none() {
				return Error(String::from(
					"packaged-launch snapshot mode needs extension_root or a prior extension-fixture step",
				));
			}

			let Host = Arg_Or(Step, Context, "host", &Context.Host());

			let CDP_Port = Arg(Step, Context, "cdp_port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(
					Context.Port("cdp_port", Endpoint::WebView2CDP_DefaultPort),
				);

			let REPL_Port = Arg(Step, Context, "repl_port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port(
					"repl_port",

					Endpoint::MountainDebugREPLProbe_DefaultPort,
				));

			let Ready_Timeout =
				Millis(Step, Context, "ready_timeout_ms", 60000);

			let Grace = Millis(Step, Context, "grace_ms", 500);

			let Stdout_Log = match Log_Path(
				Step,

				Context,

				State,

				"stdout_log",

				&Name,

				"stdout.log",
			) {
				Ok(Path_Buf) => Path_Buf,

				Err(Text) => return Error(Text),
			};

			let Stderr_Log = match Log_Path(
				Step,

				Context,

				State,

				"stderr_log",

				&Name,

				"stderr.log",
			) {
				Ok(Path_Buf) => Path_Buf,

				Err(Text) => return Error(Text),
			};

			let Request = Adapter::Packaged::Request {
				Name: Name.clone(),

				Package_Directory: PathBuf::from(&Directory),

				Workspace: Workspace.clone(),

				Arguments: Arguments.clone(),

				Extension_Root: Extension_Root.clone(),

				Extension_Mode: Extension_Mode.clone(),

				Host,

				CDP_Port,

				REPL_Port,

				Stdout_Log: Some(Stdout_Log),

				Stderr_Log: Some(Stderr_Log),

				Ready_Timeout,

				Grace,
			};

			match Adapter::Packaged::Launch(&Request) {
				Ok(Launched) => {
					let Observation = serde_json::json!({
						"cdpPort": Launched.CDP_Port,
						"environment": &Launched.Environment,
						"executablePath": Launched.Executable_Path.display().to_string(),
						"executableSHA256": &Launched.Executable_SHA256,
						"extensionMode": Extension_Mode,
						"extensionRoot": Launched.Extension_Root.as_ref().map(|Value| Value.display().to_string()),
						"launchExecuted": Launched.Launch_Executed,
						"name": Name,
						"packageDirectory": Launched.Package_Directory.display().to_string(),
						"pid": Launched.PID,
						"processID": Launched.PID,
						"replPort": Launched.REPL_Port,
						"validation": {
							"failed": &Launched.Validation.Failed,
							"pass": Launched.Validation.Pass,
						},
						"workspace": Launched.Workspace.display().to_string(),
					});

					let Observation_Name =
						Arg_Or(Step, Context, "observation", "launch");

					State
						.Observations
						.insert(Observation_Name.clone(), Observation.clone());

					let Detail = Truncate_Text(&Observation.to_string(), 600);

					State.Launched = Some(Launched);

					Apply_Assertions(
						Step,

						Context,

						State,

						&Observation,

						Some(&Observation_Name),

						true,

						&Detail,
					)
				},

				Err(Text) => Error(Text),
			}
		},

		Action::ExtensionSuite => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: extension-suite launch suppressed",
				));
			}

			let Package_Directory = match Arg(Step, Context, "package_directory")

			{
				Some(Text) if !Text.trim().is_empty() => PathBuf::from(Text),

				_ => {
					return Error(String::from(
						"extension-suite needs package_directory (--Scenario-Argument package_directory=...)",
					));
				},
			};

			let Manifest_Path = match Arg(Step, Context, "manifest") {
				Some(Text) if !Text.trim().is_empty() => PathBuf::from(Text),

				_ => {
					return Error(String::from(
						"extension-suite needs manifest (--Scenario-Argument manifest=<staged>/out/vs/land-test/manifest.json)",
					));
				},
			};

			let Manifest:Value = match std::fs::read_to_string(&Manifest_Path)
				.map_err(|Why| {
					format!(
						"extension-suite manifest {}: {Why}",

						Manifest_Path.display()
					)
				})
				.and_then(|Text| {
					serde_json::from_str::<Value>(&Text).map_err(|Why| {
						format!(
							"extension-suite manifest {} is not JSON: {Why}",

							Manifest_Path.display()
						)
					})
				}) {
				Ok(Value) => Value,

				Err(Text) => return Error(Text),
			};

			let Target_Root = Arg(Step, Context, "target_root")
				.filter(|Text| !Text.trim().is_empty())
				.map(PathBuf::from)
				.unwrap_or_else(|| Extension_Suite_Target_Root(&Manifest_Path));

			let Selected = match Arg(Step, Context, "suite")
				.filter(|Text| !Text.trim().is_empty())

			{
				Some(Text) => Parse_Paths(&Text),

				None => Vec::new(),
			};

			let Suites = match Extension_Suite_Rows(&Manifest, &Selected) {
				Ok(Rows) => Rows,

				Err(Text) => return Error(Text),
			};

			let Package = ProductionParity::Inspect_Package(&Package_Directory);

			let Executable_Text = Package
				.get("executablePath")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if Executable_Text.is_empty() || !Path::new(&Executable_Text).is_file() {
				return Error(format!(
					"extension-suite packaged Mountain executable missing under {}",

					Package_Directory.display()
				));
			}

			let Expected_Code = Arg_Or(Step, Context, "expect_code", "0")
				.parse::<i32>()
				.unwrap_or(0);

			let Timeout = Arg(Step, Context, "timeout_ms")
				.and_then(|Text| Text.parse::<u64>().ok())
				.map(Duration::from_millis);

			let Run_Dir = Run_Directory(State, Context).join("extension-suites");

			let User_Data_Root = Arg(Step, Context, "user_data_dir")
				.filter(|Text| !Text.trim().is_empty())
				.map(PathBuf::from);

			let mut Results:Vec<Value> = Vec::new();

			let mut Passed = 0usize;

			for Suite in Suites {
				let ID = Suite
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Suite_Dir = Run_Dir.join(Sanitize_File_Name(&ID));

				let Workspace = if Suite
					.get("launch")
					.and_then(|Launch| Launch.get("workspaceKind"))
					.and_then(Value::as_str)

					== Some("temporary")

				{
					let Workspace_Directory = Suite_Dir.join("workspace");

					match std::fs::create_dir_all(&Workspace_Directory) {
						Ok(()) => Some(Workspace_Directory),

						Err(Why) => {
							return Error(format!(
								"extension-suite workspace {}: {Why}",

								Workspace_Directory.display()
							));
						},
					}
				} else {
					if let Err(Why) = std::fs::create_dir_all(&Suite_Dir) {
						return Error(format!(
							"extension-suite directory {}: {Why}",

							Suite_Dir.display()
						));
					}

					None
				};

				let User_Data = User_Data_Root
					.clone()
					.unwrap_or_else(|| Suite_Dir.join("userdata"));

				if let Err(Why) = std::fs::create_dir_all(&User_Data) {
					return Error(format!(
						"extension-suite user data directory {}: {Why}",

						User_Data.display()
					));
				}

				let Arguments = match Extension_Suite_Arguments(
					&Suite,

					&Target_Root,

					Workspace.as_deref(),

					Some(&User_Data),
				) {
					Ok(Arguments) => Arguments,

					Err(Text) => return Error(Text),
				};

				let Completed = match Adapter::Process::Run(
					Path::new(&Executable_Text),

					&Arguments,

					Some(Package_Directory.as_path()),

					&[],

					Timeout,
				) {
					Ok(Completed) => Completed,

					Err(Text) => return Error(Text),
				};

				let Stdout_Log = Suite_Dir.join("stdout.log");

				let Stderr_Log = Suite_Dir.join("stderr.log");

				let _ = std::fs::write(&Stdout_Log, &Completed.Stdout);

				let _ = std::fs::write(&Stderr_Log, &Completed.Stderr);

				let Matched = Completed.Exit_Code == Some(Expected_Code);

				if Matched {
					Passed += 1;
				}

				Results.push(serde_json::json!({
					"arguments": &Arguments,
					"elapsedMilliseconds": Completed.Elapsed_Milliseconds,
					"exitCode": Completed.Exit_Code,
					"id": &ID,
					"passed": Matched,
					"status": &Completed.Status,
					"stderrLog": Stderr_Log.display().to_string(),
					"stdoutLog": Stdout_Log.display().to_string(),
				}));
			}

			let Total = Results.len();

			let Failed = Total - Passed;

			let Observation = serde_json::json!({
				"failed": Failed,
				"manifest": Manifest_Path.display().to_string(),
				"packageDirectory": Package_Directory.display().to_string(),
				"passed": Passed,
				"passedAll": Total > 0 && Failed == 0,
				"results": &Results,
				"schema": "land.extension-suite-observation/1",
				"targetRoot": Target_Root.display().to_string(),
				"total": Total,
			});

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "extension-suite");

			State
				.Observations
				.insert(Observation_Name.clone(), Observation.clone());

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Observation,

				Some(&Observation_Name),

				Total > 0 && Failed == 0,

				&Detail,
			)
		},


		Action::FixtureWorkspace => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: fixture creation suppressed",
				));
			}

			let Default_Root = Run_Directory(State, Context);

			let Root = Arg(Step, Context, "fixture_root")
				.map(PathBuf::from)
				.unwrap_or(Default_Root);

			let Name = Arg_Or(Step, Context, "name", "workspace");

			let mut Options = Fixture::Options::New(&Name);

			if let Some(Text) = Arg(Step, Context, "modified_file") {
				Options.Modified_File = Text;
			}

			if let Some(Text) = Arg(Step, Context, "untracked_file") {
				Options.Untracked_File = Text;
			}

			if let Some(Text) = Arg(Step, Context, "modified_content") {
				Options.Modified_Content = Text;
			}

			if let Some(Text) = Arg(Step, Context, "untracked_content") {
				Options.Untracked_Content = Text;
			}

			match Fixture::Workspace::Create_With(&Root, &Options) {
				Ok(Workspace) => {
					let Detail = Workspace.Path().display().to_string();

					State.Fixtures.push(Workspace);

					Pass(Detail)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::ExtensionFixture => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: extension fixture creation suppressed",
				));
			}

			let Source = Arg(Step, Context, "extension_source")
				.map(PathBuf::from)
				.unwrap_or_else(|| Context.Extension_Source());

			let Default_Destination = Run_Directory(State, Context)
				.join("profile-snapshot")
				.join("extensions");

			let Destination = Arg(Step, Context, "snapshot_root")
				.map(PathBuf::from)
				.unwrap_or(Default_Destination);

			let Snapshot =
				match Fixture::Extension::Snapshot(&Source, &Destination) {
					Ok(Snapshot) => Snapshot,

					Err(Text) => return Error(Text),
				};

			State.Extension_Snapshots.push(Snapshot);

			let Stage = Arg_Or(Step, Context, "stage", "true") != "false";

			let Staged = if Stage {
				match Fixture::Extension::Stage(&Destination) {
					Ok(Staged) => Some(Staged),

					Err(Text) => return Error(Text),
				}
			} else {
				None
			};

			let Staged_Directory =
				Staged.as_ref().map(|Item| Item.Path().display().to_string());

			if let Some(Staged) = Staged {
				State.Extension_Fixtures.push(Staged);
			}

			State.Extension_Root = Some(Destination.clone());

			let Observation = serde_json::json!({
				"command": Fixture::Extension::COMMAND_ID,
				"extensionDirectory": Fixture::Extension::EXTENSION_DIRECTORY,
				"extensionId": Fixture::Extension::EXTENSION_ID,
				"extensionRoot": Destination.display().to_string(),
				"extensionSource": Source.display().to_string(),
				"staged": Stage,
				"stagedDirectory": Staged_Directory,
			});

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "extension-fixture");

			State
				.Observations
				.insert(Observation_Name.clone(), Observation.clone());

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Observation,

				Some(&Observation_Name),

				true,

				&Detail,
			)
		},

		Action::GitFixture => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: git fixture creation suppressed",
				));
			}

			let Default_Root = Run_Directory(State, Context);

			let Root = Arg(Step, Context, "root")
				.map(PathBuf::from)
				.unwrap_or(Default_Root);

			let Name = Arg_Or(Step, Context, "name", "git");

			let mut Options = Fixture::Git::Options::New(&Name);

			if let Some(Text) = Arg(Step, Context, "modified_file") {
				Options.Modified_File = Text;
			}

			if let Some(Text) = Arg(Step, Context, "untracked_file") {
				Options.Untracked_File = Text;
			}

			if let Some(Text) = Arg(Step, Context, "staged_file") {
				Options.Staged_File = Some(Text);
			}

			if let Some(Text) = Arg(Step, Context, "baseline_commit") {
				Options.Baseline_Commit =
					!matches!(Text.as_str(), "false" | "0");
			}

			if let Some(Text) = Arg(Step, Context, "git_program") {
				Options.Git_Program = Text;
			}

			if let Some(Text) = Arg(Step, Context, "baseline_content") {
				Options.Baseline_Content = Text;
			}

			if let Some(Text) = Arg(Step, Context, "modified_content") {
				Options.Modified_Content = Text;
			}

			if let Some(Text) = Arg(Step, Context, "untracked_content") {
				Options.Untracked_Content = Text;
			}

			if let Some(Text) = Arg(Step, Context, "staged_content") {
				Options.Staged_Content = Some(Text);
			}

			match Fixture::Git::Repository::Create(&Root, &Options) {
				Ok(Repository) => {
					let Workspace = Repository.Path().display().to_string();

					let Index = State.Git_Fixtures.len();

					State.Git_Index.insert(Name.clone(), Index);

					State.Git_Fixtures.push(Repository);

					let Observation_Name =
						Arg_Or(Step, Context, "observation", &Name);

					let Observation = match State.Git_Fixtures.get(Index) {
						Some(Repository) => {
							match Repository.Observe() {
								Ok(Observation) => Observation,

								Err(Text) => return Error(Text),
							}
						},

						None => {
							return Error(String::from(
								"git fixture registration failed",
							));
						},
					};

					State.Observations.insert(Observation_Name, Observation);

					Pass(format!("fixture={Name} workspace={Workspace}"))
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::GitObserve => {
			let Name = Arg_Or(Step, Context, "fixture", "git");

			Git_After_Action(Step, Context, State, &Name)
		},

		Action::GitStage => {
			if Context.DryRun {
				return Skip(String::from("dry run: git stage suppressed"));
			}

			let Name = Arg_Or(Step, Context, "fixture", "git");

			let Paths = Parse_Paths(&Arg_Or(Step, Context, "paths", ""));

			if Paths.is_empty() {
				return Error(String::from("git-stage needs paths"));
			}

			let Result = match Git_Fixture(State, &Name) {
				Ok(Repository) => Repository.Stage(&Paths),

				Err(Text) => return Error(Text),
			};

			if let Err(Text) = Result {
				return Error(Text);
			}

			Git_After_Action(Step, Context, State, &Name)
		},

		Action::GitUnstage => {
			if Context.DryRun {
				return Skip(String::from("dry run: git unstage suppressed"));
			}

			let Name = Arg_Or(Step, Context, "fixture", "git");

			let Paths = Parse_Paths(&Arg_Or(Step, Context, "paths", ""));

			if Paths.is_empty() {
				return Error(String::from("git-unstage needs paths"));
			}

			let Result = match Git_Fixture(State, &Name) {
				Ok(Repository) => Repository.Unstage(&Paths),

				Err(Text) => return Error(Text),
			};

			if let Err(Text) = Result {
				return Error(Text);
			}

			Git_After_Action(Step, Context, State, &Name)
		},

		Action::PackageBinding => {
			let Package_Directory = Arg(Step, Context, "package_directory")
				.map(PathBuf::from)
				.unwrap_or_else(|| Context.Package_Directory());

			let Extension_Root = Arg(Step, Context, "extension_root")
				.map(PathBuf::from)
				.or_else(|| {
					State
						.Launched
						.as_ref()
						.and_then(|Launched| Launched.Extension_Root.clone())
				})
				.or_else(|| State.Extension_Root.clone())
				.unwrap_or_else(|| Context.Extension_Source());

			let Package_Value =
				ProductionParity::Inspect_Package(&Package_Directory);

			let Extension_Value =
				ProductionParity::Read_Extension_Directory(&Extension_Root);

			let Launch_Evidence = match State.Launched.as_ref() {
				Some(Launched) => {
					serde_json::json!({
						"executablePath": Launched.Executable_Path.display().to_string(),
						"executableSHA256": &Launched.Executable_SHA256,
						"extensionRoot": Launched.Extension_Root.as_ref().map(|Value| Value.display().to_string()),
						"launchExecuted": Launched.Launch_Executed,
						"packageDirectory": Launched.Package_Directory.display().to_string(),
						"pid": Launched.PID,
						"processID": Launched.PID,
						"workspace": Launched.Workspace.display().to_string(),
					})
				},

				None => {
					serde_json::json!({
						"launchExecuted": false,
						"processID": Value::Null,
					})
				},
			};

			let mut Package_With_Launch = Package_Value.clone();

			if let Some(Object) = Package_With_Launch.as_object_mut() {
				Object.insert(
					String::from("launchExecuted"),

					Launch_Evidence
						.get("launchExecuted")
						.cloned()
						.unwrap_or(Value::Bool(false)),
				);

				Object.insert(
					String::from("processID"),

					Launch_Evidence
						.get("processID")
						.cloned()
						.unwrap_or(Value::Null),
				);
			}

			let Expected_SHA256 = Arg(Step, Context, "expected_sha256")
				.filter(|Text| !Text.trim().is_empty())
				.or_else(|| {
					Package_With_Launch
						.get("build")
						.and_then(|Build| Build.get("declaredExecutableSHA256"))
						.and_then(Value::as_str)
						.filter(|Text| !Text.is_empty())
						.map(str::to_string)
				})
				.or_else(|| {
					Package_With_Launch
						.get("executableSHA256")
						.and_then(Value::as_str)
						.filter(|Text| !Text.is_empty())
						.map(str::to_string)
				});

			let Expected_PID = match Arg(Step, Context, "expected_pid")
				.filter(|Text| !Text.trim().is_empty())

			{
				Some(Text) => {
					match Text.trim().parse::<u32>() {
						Ok(Value) => Some(Value),

						Err(_) => {
							return Error(format!(
								"package-binding expected_pid `{Text}` is not a process id"
							));
						},
					}
				},

				None => State.Launched.as_ref().map(|Launched| Launched.PID),
			};

			let Expected_Extension_Root =
				Arg(Step, Context, "expected_extension_root")
					.filter(|Text| !Text.trim().is_empty())
					.or_else(|| {
						State.Launched.as_ref().and_then(|Launched| {
							Launched
								.Extension_Root
								.as_ref()
								.map(|Value| Value.display().to_string())
						})
					})
					.or_else(|| {
						State
							.Extension_Root
							.as_ref()
							.map(|Value| Value.display().to_string())
					})
					.or_else(|| Some(Extension_Root.display().to_string()));

			let Process_ID = match Arg(Step, Context, "process_id")
				.filter(|Text| !Text.trim().is_empty())

			{
				Some(Text) => {
					match Text.trim().parse::<u32>() {
						Ok(Value) => Some(Value),

						Err(_) => {
							return Error(format!(
								"package-binding process_id `{Text}` is not a process id"
							));
						},
					}
				},

				None => State.Launched.as_ref().map(|Launched| Launched.PID),
			};

			let Require_Launch =
				Arg_Or(Step, Context, "require_launch", "false") == "true";

			let Gate = ProductionParity::Binding::Evaluate(
				&Package_With_Launch,

				&Extension_Value,

				&ProductionParity::Binding::Request {
					Expected_SHA256,

					Expected_PID,

					Expected_Extension_Root,

					Require_Prettier: Arg_Or(
						Step,

						Context,

						"require_prettier",

						"false",
					) == "true",

					Require_Launch,

					Process_ID,
				},
			);

			let Observation = serde_json::json!({
				"binding": &Gate.Value,
				"extension": &Extension_Value,
				"failed": &Gate.Failed,
				"launch": &Launch_Evidence,
				"package": &Package_With_Launch,
				"pass": Gate.Pass,
			});

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "package-binding");

			State
				.Observations
				.insert(Observation_Name.clone(), Observation.clone());

			State.Package = Some(Package_With_Launch);

			State.Extensions = Some(Extension_Value);

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Observation,

				Some(&Observation_Name),

				Gate.Pass,

				&Detail,
			)
		},

		Action::Diagnostics => {
			if Arg_Or(Step, Context, "reset", "false") == "true" {
				Hosted::Diagnostic::Reset();
			}

			let Snapshot = Hosted::Diagnostic::Read();

			let mut Counters = serde_json::Map::new();

			for (Code, Count) in &Snapshot.Counters {
				Counters.insert(
					Code.As_Str().to_string(),

					serde_json::json!(Count),
				);
			}

			let mut Recent: Vec<Value> = Vec::new();

			for Record in &Snapshot.Recent {
				let Fields: serde_json::Map<String, Value> = Record
					.Fields
					.iter()
					.map(|(Key, Value)| {
						(Key.clone(), Value::String(Value.clone()))
					})
					.collect();

				Recent.push(serde_json::json!({
					"code": Record.Code.As_Str(),
					"correlation": {
						"requestID": Record.Correlation.RequestID,
						"runID": Record.Correlation.RunID,
						"sessionID": Record.Correlation.SessionID,
					},
					"fields": Value::Object(Fields),
					"message": Record.Message,
					"severity": Record.Severity.As_Str(),
					"timestampMillis": Record.TimestampMillis,
				}));
			}

			let Observation = serde_json::json!({
				"counters": Value::Object(Counters),
				"distinct": Snapshot.Distinct,
				"dropped": Snapshot.Dropped,
				"recent": Recent,
				"total": Snapshot.Total,
			});

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "diagnostics");

			State
				.Observations
				.insert(Observation_Name.clone(), Observation.clone());

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			Apply_Assertions(
				Step,

				Context,

				State,

				&Observation,

				Some(&Observation_Name),

				true,

				&Detail,
			)
		},

		Action::ParityEnvironment => {
			let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

			let Run_Dir = Run_Directory(State, Context);

			let Workspace =
				Arg(Step, Context, "workspace").unwrap_or_else(|| {
					Run_Dir.join("workspace").display().to_string()
				});

			let Snapshot = Mode == "snapshot";

			let Extension_Root =
				Arg(Step, Context, "extension_root").or_else(|| {
					if Snapshot {
						Some(
							Run_Dir
								.join("profile-snapshot")
								.join("extensions")
								.display()
								.to_string(),
						)
					} else {
						None
					}
				});

			match ProductionParity::Environment::Build(
				&Workspace,

				Extension_Root.as_deref(),

				&Mode,
			) {
				Ok(Environment) => {
					let Gate = ProductionParity::Environment::Validate(
						&Environment,

						&Mode,
					);

					let Detail = serde_json::to_string(&serde_json::json!({
						"environment": Environment,
						"failed": Gate.Failed,
						"pass": Gate.Pass,
					}))
					.unwrap_or_else(|_| String::from("{}"));

					let Passed = Gate.Pass;

					State.Observations.insert(
						Arg_Or(Step, Context, "observation", "environment"),

						serde_json::json!({
							"environment": &Environment,
							"failed": &Gate.Failed,
							"pass": Gate.Pass,
						}),
					);

					State.Environment = Some(Environment);

					State.Gate = Some(Gate);

					if Passed { Pass(Detail) } else { Fail(Detail) }
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::ParityPackage => {
			let Directory =
				Arg(Step, Context, "directory").unwrap_or_else(|| {
					Context.Package_Directory().display().to_string()
				});

			let Package =
				ProductionParity::Inspect_Package(Path::new(&Directory));

			let Detail = serde_json::to_string(&serde_json::json!({
				"builtinGitPresent": Package.get("builtinGitPresent"),
				"directory": Package.get("directory"),
				"executableExists": Package.get("executableExists"),
			}))
			.unwrap_or_else(|_| String::from("{}"));

			State.Observations.insert(
				Arg_Or(Step, Context, "observation", "package"),

				Package.clone(),
			);

			State.Package = Some(Package);

			Pass(Detail)
		},

		Action::ParityExtension => {
			let Default_Directory = State
				.Extension_Root
				.as_ref()
				.map(|Value| Value.display().to_string())
				.unwrap_or_else(|| {
					Context.Extension_Source().display().to_string()
				});

			let Directory =
				Arg(Step, Context, "directory").unwrap_or(Default_Directory);

			let Evidence = ProductionParity::Read_Extension_Directory(
				Path::new(&Directory),
			);

			let Count = Evidence
				.get("extensionDirectories")
				.and_then(Value::as_array)
				.map(Vec::len)
				.unwrap_or(0);

			let Detail = serde_json::to_string(&serde_json::json!({
				"directory": Evidence.get("directory"),
				"exists": Evidence.get("exists"),
				"extensionCount": Count,
				"prettierExtensionPresent": Evidence.get("prettierExtensionPresent"),
			}))
			.unwrap_or_else(|_| String::from("{}"));

			State.Observations.insert(
				Arg_Or(Step, Context, "observation", "extension"),

				Evidence.clone(),
			);

			State.Extensions = Some(Evidence);

			Pass(Detail)
		},

		Action::ParityPlan => {
			let Run_Dir = Arg(Step, Context, "run_directory")
				.map(PathBuf::from)
				.unwrap_or_else(|| Run_Directory(State, Context));

			let Extension_Source = Arg(Step, Context, "extension_source")
				.unwrap_or_else(|| {
					Context.Extension_Source().display().to_string()
				});

			let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

			let Snapshot = Mode == "snapshot";

			let Workspace = Run_Dir.join("workspace");

			let Effective = if Snapshot {
				Run_Dir
					.join("profile-snapshot")
					.join("extensions")
					.display()
					.to_string()
			} else {
				Extension_Source
			};

			let Active = Arg(Step, Context, "active_file")
				.map(PathBuf::from)
				.unwrap_or_else(|| Workspace.join("src").join("app.js"));

			let Modified = Arg_Or(Step, Context, "modified_file", "src/app.js");

			let Untracked = Arg_Or(
				Step,

				Context,

				"untracked_file",

				"notes/untracked-note.txt",
			);

			let Modified_Name = Path::new(&Modified)
				.file_name()
				.map(|Value| Value.to_string_lossy().into_owned())
				.unwrap_or_else(|| Modified.clone());

			let Untracked_Name = Path::new(&Untracked)
				.file_name()
				.map(|Value| Value.to_string_lossy().into_owned())
				.unwrap_or_else(|| Untracked.clone());

			let Planned = serde_json::json!({
				"activeFilePath": Active.display().to_string(),
				"effectiveExtensionRoot": Effective,
				"expectedChangedFiles": [Modified_Name, Untracked_Name],
				"extensionMode": Mode,
				"extensionSnapshotRequired": Snapshot,
				"modifiedFile": Modified,
				"runDirectory": Run_Dir.display().to_string(),
				"untrackedFile": Untracked,
				"workspacePath": Workspace.display().to_string(),
			});

			let Detail = Planned.to_string();

			State.Observations.insert(
				Arg_Or(Step, Context, "observation", "planned-run"),

				Planned.clone(),
			);

			State.Planned_Run = Some(Planned);

			Pass(Detail)
		},

		Action::ParityReport => {
			let Generated_At = State.Generated_At.clone();

			let Environment = State.Environment.clone().unwrap_or_default();

			let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

			let Validation = match &State.Gate {
				Some(Gate) => {
					ProductionParity::Validation_JSON(Gate, &Environment, &Mode)
				},

				None => Value::Null,
			};

			let Extension_Host_Log = match &State.Located {
				Some(Located) => {
					match &Located.Selected {
						Some(Entry) => {
							serde_json::to_value(Entry).unwrap_or(Value::Null)
						},

						None => {
							serde_json::json!({
								"exists": false,
								"path": Located.Candidates.first(),
							})
						},
					}
				},

				None => Value::Null,
			};

			let Validation_Pass =
				State.Gate.as_ref().map(|Gate| Gate.Pass).unwrap_or(false);

			let Expected_SHA256 = Arg(Step, Context, "expect_sha256")
				.filter(|Value| !Value.trim().is_empty());

			let Expected_PID = match Arg(Step, Context, "expect_pid")
				.filter(|Value| !Value.trim().is_empty())

			{
				Some(Text) => {
					match Text.trim().parse::<u32>() {
						Ok(Value) => Some(Value),

						Err(_) => {
							return Error(format!(
								"parity-report expect_pid `{Text}` is not a process id"
							));
						},
					}
				},

				None => None,
			};

			let Expected_Extension_Root = Arg(Step, Context, "extension_root")
				.filter(|Value| !Value.trim().is_empty());

			let Process_ID = match Arg(Step, Context, "process_id")
				.filter(|Value| !Value.trim().is_empty())

			{
				Some(Text) => {
					match Text.trim().parse::<u32>() {
						Ok(Value) => Some(Value),

						Err(_) => {
							return Error(format!(
								"parity-report process_id `{Text}` is not a process id"
							));
						},
					}
				},

				None => None,
			};

			let Require_Binding =
				Arg_Or(Step, Context, "require_binding", "false") == "true";

			let Require_Launch =
				Arg_Or(Step, Context, "require_launch", "false") == "true";

			let Package_Value = State.Package.clone().unwrap_or(Value::Null);

			let Extension_Value =
				State.Extensions.clone().unwrap_or(Value::Null);

			let Binding_Gate = ProductionParity::Binding::Evaluate(
				&Package_Value,

				&Extension_Value,

				&ProductionParity::Binding::Request {
					Expected_SHA256,
					Expected_PID,
					Expected_Extension_Root,
					Require_Prettier: Arg_Or(
						Step,

						Context,

						"require_prettier",

						"true",
					) != "false",
					Require_Launch,
					Process_ID,
				},
			);

			let Binding_Pass = Binding_Gate.Pass;

			let Report_Value = serde_json::json!({
				"extensionHostLog": Extension_Host_Log,
				"extensionSource": Extension_Value,
				"gate": {
					"note": "Plan only: no Mountain.exe was launched, no user state was touched, and no gate was evaluated. Run --launch for a real gate report.",
					"pass": Value::Null,
				},
				"generatedAt": Generated_At,
				"lane": ProductionParity::LANE,
				"launchEnvironment": Environment,
				"launchEnvironmentValidation": Validation,
				"launchExecuted": false,
				"limitations": ProductionParity::Limitations(),
				"mode": "plan",
				"package": Package_Value,
				"packageBinding": Binding_Gate.Value,
				"plannedRun": State.Planned_Run.clone().unwrap_or(Value::Null),
				"schema": ProductionParity::SCHEMA,
			});

			State
				.Artifacts
				.insert(String::from("parity_report"), Report_Value.clone());

			if let Some(Output) = Arg(Step, Context, "output")
				.filter(|Value| !Value.is_empty())
				.or_else(|| Context.Overrides.get("parity_output").cloned())

			{
				let mut Text = serde_json::to_string_pretty(&Report_Value)
					.unwrap_or_else(|_| String::from("{}"));

				Text.push('\n');

				if let Err(Error_Text) =
					Hosted::File::WriteAtomic::Fn(Path::new(&Output), &Text)

				{
					return Error(Error_Text);
				}
			}

			let Detail = format!(
				"schema={} launchExecuted=false validationPass={} bindingPass={}",

				ProductionParity::SCHEMA,

				Validation_Pass,

				Binding_Pass
			);

			if Validation_Pass && (!Require_Binding || Binding_Pass) {
				Pass(Detail)
			} else {
				Fail(Detail)
			}
		},
	}
}

/// Builds the in-page expression that resolves one SCM resource state from
/// `__CEL_SERVICES__.SCM` and executes the real workbench command with that
/// resource appended to the declared arguments.
fn SCM_Command_Script(
	Command: &str,

	Arguments: &[Value],

	Path_Text: &str,
) -> String {

	let Command_JSON =
		serde_json::to_string(Command).unwrap_or_else(|_| String::from("\"\""));

	let Arguments_JSON =
		serde_json::to_string(Arguments).unwrap_or_else(|_| String::from("[]"));

	let Wanted = serde_json::to_string(Path_Text)
		.unwrap_or_else(|_| String::from("\"\""));

	format!(
		r#"(async () => {{
  const services = globalThis.__CEL_SERVICES__ || {{}};
  const scm = services.SCM || services.SCMService || null;
  if (!scm) return {{ ok: false, error: 'SCM service unavailable' }};
  const repositories = [];
  try {{
    const raw = scm.repositories;
    if (raw && typeof raw[Symbol.iterator] === 'function') for (const repository of raw) repositories.push(repository);
    else if (raw) repositories.push(...Array.from(raw));
  }} catch {{}}
  const wanted = {Wanted};
  let resource = null;
  for (const repository of repositories) {{
    const provider = repository?.provider ?? repository ?? {{}};
    let groups = [];
    try {{ groups = Array.from(provider.groups ?? []); }} catch {{}}
    for (const group of groups) {{
      let resources = [];
      try {{ resources = Array.from(group?.resources ?? []); }} catch {{}}
      for (const candidate of resources) {{
        const uri = candidate?.resourceUri;
        const path = String(uri?.fsPath ?? uri?.path ?? uri ?? '').replace(/\\/g, '/');
        if (path === wanted || path.endsWith('/' + wanted)) {{ resource = candidate; break; }}
      }}
      if (resource) break;
    }}
    if (resource) break;
  }}
  if (!resource) return {{ ok: false, resourceFound: false, error: 'SCM resource not found: ' + wanted }};
  const workbench = globalThis.__CEL_WORKBENCH__;
  const command = {Command_JSON};
  const args = {Arguments_JSON};
  if (!workbench || !workbench.commands || typeof workbench.commands.executeCommand !== 'function') {{
    return {{ ok: false, resourceFound: true, error: 'workbench command facade unavailable' }};
  }}
  try {{
    const value = await workbench.commands.executeCommand(command, ...args, resource);
    return {{ ok: true, resourceFound: true, value: value === undefined ? null : value }};
  }} catch (error) {{
    return {{ ok: false, resourceFound: true, error: String(error && error.message ? error.message : error) }};
  }}
}})()"#
	)
}

/// Builds the in-page expression that executes one workbench command through
/// the workbench facade (the CDP fallback of `workbench-command`).
fn Workbench_Command_Script(Command: &str, Arguments: &[Value]) -> String {

	let Command_JSON =
		serde_json::to_string(Command).unwrap_or_else(|_| String::from("\"\""));

	let Arguments_JSON =
		serde_json::to_string(Arguments).unwrap_or_else(|_| String::from("[]"));

	format!(
		r#"(async () => {{
  const workbench = globalThis.__CEL_WORKBENCH__;
  const command = {Command_JSON};
  const args = {Arguments_JSON};
  if (!workbench || !workbench.commands || typeof workbench.commands.executeCommand !== 'function') {{
    return {{ ok: false, error: 'workbench command facade unavailable' }};
  }}
  try {{
    const value = await workbench.commands.executeCommand(command, ...args);
    return {{ ok: true, value: value === undefined ? null : value }};
  }} catch (error) {{
    return {{ ok: false, error: String(error && error.message ? error.message : error) }};
  }}
}})()"#
	)
}

/// Bounds text to `Limit` characters.
fn Truncate_Text(Text: &str, Limit: usize) -> String {

	Text.chars().take(Limit).collect()
}

/// Resolves a built-in identifier or a TOML file path to a definition.
pub fn Resolve(Scenario: &str) -> Result<Definition, String> {

	if let Some(Text) = Builtin::Text(Scenario) {
		return Schema::Parse(Text);
	}

	let Path = Path::new(Scenario);

	if Path.is_file() {
		return Schema::Parse(&std::fs::read_to_string(Path).map_err(
			|Error| format!("scenario {}: {Error}", Path.display()),
		)?);
	}

	Err(format!(
		"unknown scenario `{Scenario}`; built-in scenarios: {}",

		Builtin::Identifiers().join(", ")
	))
}

/// Runs one scenario to a finalized report through the shared pass-outcome
/// cache; a verified pass replays its cached report and artifacts, failures
/// never cache and negative-control or dry-run scenarios always execute.
pub fn Run(
	Land_Root: &Path,

	Scenario: &str,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,
) -> Result<Run_Result, String> {

	Run_With_Mode(Land_Root, Scenario, DryRun, Overrides, false)
}

/// Runs one scenario with an explicit cache bypass for Full/Release runs and
/// callers that must execute uncached; telemetry still records the run.
pub fn Run_With_Mode(
	Land_Root: &Path,

	Scenario: &str,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,

	Bypass_Cache: bool,
) -> Result<Run_Result, String> {

	let Definition = Resolve(Scenario)?;

	let (Verdict, Measured) = Hosted::Stage::Measure(|| {
		super::Cache::Run_Outcome_With(
			Land_Root,

			&Definition,

			DryRun,

			Overrides,

			Bypass_Cache,

			|| Run_Steps(Land_Root, &Definition, DryRun, Overrides),
		)
	});

	let mut Detail = Hosted::Stage::Detail::New(Verdict.Cache, Verdict.Why)
		.With_Success(Verdict.Result.is_ok())
		.With_Changed(Verdict.Recorded);

	if let Some(Digest) = Verdict.Input_Digest.as_ref() {
		Detail = Detail.With_Input(Digest.as_str());
	}

	if let Some(Digest) = Verdict.Output_Digest.as_ref() {
		Detail = Detail.With_Output(Digest.as_str());
	}

	::Generator::Stage::Record(
		"Maintain.Test",

		super::Cache::Owner,

		Measured,

		Detail,
	);

	Verdict.Result
}

/// Execute the declared steps of one resolved scenario into a finalized report.
fn Run_Steps(
	Land_Root: &Path,

	Definition: &Definition,

	DryRun: bool,

	Overrides: &BBTreeMap<String, String>,
) -> Result<Run_Result, String> {

	let Context = Context::New(Land_Root, DryRun, Overrides.clone());

	let Started_At = Instant::now();

	let mut Report = Report::Create(Definition, Definition.Metadata.clone());

	Report.Started_At = Some(Timestamp());

	let mut State =
		State::New(Report.Generated_At.clone(), Definition.ID.clone());

	for Step in &Definition.Steps {
		let Step_Started = Instant::now();

		let Title = Step.Title.clone().unwrap_or_else(|| Step.ID.clone());

		let Expect = Step.Expect.as_deref().unwrap_or("pass");

		let Outcome = if Expect == "skip" {
			Skip(String::from("expected skip"))
		} else {
			let Outcome = Execute(Step, &Context, &mut State);

			if Expect == "fail" {
				match Outcome.Status {
					Status::Pass => {
						Fail(format!(
							"expected failure: {}",

							Outcome.Detail.unwrap_or_default()
						))
					},

					Status::Fail => {
						Pass(format!(
							"expected failure: {}",

							Outcome.Detail.unwrap_or_default()
						))
					},

					_ => Outcome,
				}
			} else {
				Outcome
			}
		};

		Report::Record(
			&mut Report,

			Step_Result {
				ID: Step.ID.clone(),

				Area: Step.Area.clone(),

				Title,

				Status: Outcome.Status,

				Duration_Milliseconds: Step_Started.elapsed().as_millis()

					as u64,

				Detail: Outcome.Detail,

				Error: Outcome.Error,
			},
		);
	}

	if !State.Outcomes.is_empty() {
		State.Artifacts.insert(
			String::from("outcomes"),

			serde_json::to_value(&State.Outcomes).unwrap_or(Value::Null),
		);
	}

	State.Cleanup();

	let Artifacts = std::mem::take(&mut State.Artifacts);

	Report::Finalize(&mut Report, Started_At.elapsed().as_millis() as u64);

	Ok(Run_Result { Report, Artifacts })
}

// Canonical ScenarioContext Container kind (`Body = Context`).
Carrier::Define_Container_Kind!(
	ContextKind,

	"ScenarioContext",

	Context,

	Columns = ["Land_Root", "Run_Root", "DryRun", "Overrides"]
);

/// Canonical Container row for one Context.
pub type ContextContainer = Carrier::Row<ContextKind>;

impl Context {

	/// Wraps this Context row as one canonical Container row.
	pub fn As_Container(&self) -> ContextContainer {
		ContextContainer::From_Body(
			format!("ScenarioContext:{}", self.DryRun),

			self.clone(),
		)
	}
}

// Canonical ScenarioRun_Result Container kind (`Body = Run_Result`).
Carrier::Define_Container_Kind!(
	Run_ResultKind,

	"ScenarioRun_Result",

	Run_Result,

	Columns = ["Report", "Artifacts"]
);

/// Canonical Container row for one Run_Result.
pub type Run_ResultContainer = Carrier::Row<Run_ResultKind>;

impl Run_Result {

	/// Wraps this Run_Result row as one canonical Container row.
	pub fn As_Container(&self) -> Run_ResultContainer {
		Run_ResultContainer::From_Body(
			String::from("ScenarioRun_Result"),

			self.clone(),
		)
	}
}

use std::{
	path::{Path, PathBuf},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;

use Common::Generated::Endpoint;

use serde_json::Value;

use super::{
	Adapter,
	Assertion,
	Builtin,
	Conformance,
	Fixture,
	Log,
	Model::{Action, Definition, Status, Step},
	Observer,
	ProductionParity,
	Report,
	Report::{Step_Result, Timestamp},
	Schema,
};
