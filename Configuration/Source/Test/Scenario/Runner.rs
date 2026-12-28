//! # Test::Scenario::Runner: execute one declarative scenario into a report
//!
//! ## Contract
//!
//! - `Context`: the run inputs shared by every step: the Land root, the notes
//!   root (the sibling `.notes` directory), the dry-run flag and the
//!   `--Scenario-Argument` overrides.
//! - `Run(Land_Root, Scenario, DryRun, Overrides) -> Result<Run_Result,
//!   String>`: resolves `Scenario` as a built-in identifier or a TOML file
//!   path, executes the declared steps in order through the typed `Action`
//!   switch, records every result and finalizes the report. A step failure
//!   never aborts the run; only an unknown or invalid scenario is an `Err`.
//! - Every step runs with its own `Instant` timer; a returned `Outcome` maps to
//!   `PASS`/`FAIL`/`SKIP`/`ERROR` and `Expect = "fail"` inverts `PASS` and
//!   `FAIL`; `Expect = "skip"` records `SKIP` without executing the action.
//! - Stateful resources created by steps (owned processes, workspace fixtures,
//!   named leases, REPL/CDP connections) are cleaned up before the report is
//!   finalized, in reverse acquisition order.
//! - `Artifacts`: structured artifacts steps recorded (for example
//!   `parity_report`), returned beside the report so the command can write
//!   them.
//! - `MUST` route every side effect through `Test::Scenario::Adapter`,
//!   `Test::Scenario::Fixture`, `Test::Scenario::Log` or
//!   `Test::Scenario::ProductionParity`; the runner declares no socket, child
//!   process or report format of its own.
//!
//! ## Limits
//!
//! - `DryRun` suppresses every mutating or launching action with `SKIP`; pure
//!   plan and log steps still execute.
//! - One scenario runs sequentially on the calling thread.

/// One step outcome before the scenario expectation is applied.
struct Outcome {

	Status:Status,

	Detail:Option<String>,

	Error:Option<String>,
}

/// The inputs shared by every step of one run.
#[derive(Clone, Debug)]
pub struct Context {

	/// The Land repository root.
	pub Land_Root:PathBuf,

	/// The sibling `.notes` root holding external tooling outputs.
	pub Notes_Root:PathBuf,

	/// Whether mutating and launching actions are suppressed.
	pub DryRun:bool,

	/// `--Scenario-Argument` overrides.
	pub Overrides:BTreeMap<String, String>,
}

impl Context {

	/// Builds a context for `Land_Root` and the given overrides.
	pub fn New(
		Land_Root:&Path,

		DryRun:bool,

		Overrides:BTreeMap<String, String>,
	) -> Self {
		let Notes_Root = Overrides
			.get("notes_root")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				Land_Root
					.parent()
					.map(|Parent| Parent.join(".notes"))
					.unwrap_or_else(|| Land_Root.join(".notes"))
			});

		Self {
			Land_Root:Land_Root.to_path_buf(),

			Notes_Root,

			DryRun,

			Overrides,
		}
	}

	/// The packaged app directory the plan inspects.
	pub fn Package_Directory(&self) -> PathBuf {
		self.Overrides
			.get("package_directory")
			.map(PathBuf::from)
			.unwrap_or_else(|| {
				self.Notes_Root
					.join("built")
					.join("win-x64")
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
			|| {
				self.Notes_Root
					.join("build-matrix")
					.join("production-parity")
					.join("runs")
			},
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
	pub fn Port(&self, Key:&str, Default:u16) -> u16 {
		self.Overrides
			.get(Key)
			.and_then(|Value| Value.parse::<u16>().ok())
			.unwrap_or(Default)
	}
}

/// Stateful resources one run acquires.
struct State {

	Generated_At:String,

	Scenario_ID:String,

	Environment:Option<BTreeMap<String, String>>,

	Gate:Option<ProductionParity::Environment::Gate>,

	Package:Option<Value>,

	Extensions:Option<Value>,

	Planned_Run:Option<Value>,

	Located:Option<Log::Locate::Located>,

	Summary:Option<Log::Summary>,

	Repl:Option<Adapter::REPL::Client>,

	CDP:Option<Adapter::CDP::Client>,

	Owned:Vec<Adapter::Process::Owned>,

	Fixtures:Vec<Fixture::Workspace>,

	Git_Fixtures:Vec<Fixture::Git::Repository>,

	Git_Index:BTreeMap<String, usize>,

	Leases:Vec<Fixture::Lease>,

	Observations:BTreeMap<String, Value>,

	Outcomes:Vec<Assertion::Outcome>,

	Log_Directory:Option<PathBuf>,

	Artifacts:BTreeMap<String, Value>,
}

impl State {

	fn New(Generated_At:String, Scenario_ID:String) -> Self {
		Self {
			Generated_At,

			Scenario_ID,

			Environment:None,

			Gate:None,

			Package:None,

			Extensions:None,

			Planned_Run:None,

			Located:None,

			Summary:None,

			Repl:None,

			CDP:None,

			Owned:Vec::new(),

			Fixtures:Vec::new(),

			Git_Fixtures:Vec::new(),

			Git_Index:BTreeMap::new(),

			Leases:Vec::new(),

			Observations:BTreeMap::new(),

			Outcomes:Vec::new(),

			Log_Directory:None,

			Artifacts:BTreeMap::new(),
		}
	}

	/// Releases every resource in reverse acquisition order.
	fn Cleanup(&mut self) {
		self.Git_Fixtures.clear();

		self.Leases.clear();

		self.Fixtures.clear();

		self.Owned.clear();

		if let Some(mut Client) = self.Repl.take() {
			Client.Close();
		}

		if let Some(mut Client) = self.CDP.take() {
			Client.Close();
		}
	}
}

/// One finished scenario run.
pub struct Run_Result {

	/// The generic `land.scenario-runner.report/1` report.
	pub Report:Report::Report,

	/// Structured artifacts steps recorded.
	pub Artifacts:BTreeMap<String, Value>,
}

/// Reads a step argument, then a context override.
fn Arg(Step:&Step, Context:&Context, Key:&str) -> Option<String> {

	Step.Argument(Key)
		.map(str::to_string)
		.or_else(|| Context.Overrides.get(Key).cloned())
}

/// Reads a step argument or a default.
fn Arg_Or(Step:&Step, Context:&Context, Key:&str, Default:&str) -> String {

	Arg(Step, Context, Key).unwrap_or_else(|| Default.to_string())
}

/// Reads a millisecond timeout argument or a default.
fn Millis(Step:&Step, Context:&Context, Key:&str, Default:u64) -> Duration {

	Duration::from_millis(
		Arg(Step, Context, Key)
			.and_then(|Value| Value.parse::<u64>().ok())
			.unwrap_or(Default),
	)
}

/// Splits a whitespace-separated argument string.
fn Split_Arguments(Text:&str) -> Vec<String> {

	Text.split_whitespace().map(str::to_string).collect()
}

fn Pass(Detail:String) -> Outcome {

	Outcome { Status:Status::Pass, Detail:Some(Detail), Error:None }
}

fn Fail(Detail:String) -> Outcome {

	Outcome { Status:Status::Fail, Detail:Some(Detail), Error:None }
}

fn Error(Text:String) -> Outcome {

	Outcome { Status:Status::Error, Detail:None, Error:Some(Text) }
}

fn Skip(Detail:String) -> Outcome {

	Outcome { Status:Status::Skip, Detail:Some(Detail), Error:None }
}

/// Parses `KEY=VALUE;KEY2=VALUE2` (semicolon or newline separated) into
/// explicit environment entries; a malformed entry is refused.
fn Parse_Environment(Text:&str) -> Result<Vec<(String, String)>, String> {

	let mut Entries:Vec<(String, String)> = Vec::new();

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
fn Parse_Paths(Text:&str) -> Vec<String> {

	Text.split(',')
		.map(str::trim)
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}

/// Sanitizes one log file name component.
fn Sanitize_File_Name(Text:&str) -> String {

	let Clean:String = Text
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
	Step:&Step,

	Context:&Context,
) -> Result<Option<Vec<Assertion::Assertion>>, String> {

	match Arg(Step, Context, "assertions") {
		Some(Text) if !Text.trim().is_empty() => {
			Assertion::Parse_List(&Text).map(Some)
		},

		_ => Ok(None),
	}
}

/// Writes one outcome document as pretty JSON with a trailing newline.
fn Write_Outcome(Outcome:&Assertion::Outcome, At:&Path) -> Result<(), String> {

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
	Step:&Step,

	Context:&Context,

	State:&mut State,

	Actual:&Value,

	Observation:Option<&str>,

	Rules:&[Assertion::Assertion],

	Base_Matched:bool,

	Detail:&str,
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
	Step:&Step,

	Context:&Context,

	State:&mut State,

	Actual:&Value,

	Observation:Option<&str>,

	Base_Matched:bool,

	Detail:&str,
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
fn Is_Ready(Value:&Value) -> bool {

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

/// The run-scoped log directory under `.notes/build-matrix/scenario-runs/`,
/// created on first use.
fn Log_Directory(
	State:&mut State,

	Context:&Context,
) -> Result<PathBuf, String> {

	if let Some(Directory) = &State.Log_Directory {
		return Ok(Directory.clone());
	}

	let Directory =
		Context.Notes_Root.join("build-matrix").join("scenario-runs").join(
			format!(
				"run-{}",

				ProductionParity::Timestamp_For_File(&State.Generated_At)
			),
		);

	std::fs::create_dir_all(&Directory).map_err(|Error| {
		format!("scenario log directory {}: {Error}", Directory.display())
	})?;

	State.Log_Directory = Some(Directory.clone());

	Ok(Directory)
}

/// Resolves one run-scoped log file path: an explicit `Key` argument (absolute
/// or relative to the log directory) or `<directory>/<prefix>.<suffix>`.
fn Log_Path(
	Step:&Step,

	Context:&Context,

	State:&mut State,

	Key:&str,

	Prefix:&str,

	Suffix:&str,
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
	State:&'a State,

	Name:&str,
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
/// optional typed assertions.
fn Git_After_Action(
	Step:&Step,

	Context:&Context,

	State:&mut State,

	Name:&str,
) -> Outcome {

	let Observation_Name = Arg_Or(Step, Context, "observation", Name);

	let Observation = match Git_Fixture(State, Name) {
		Ok(Repository) => {
			match Repository.Observe() {
				Ok(Observation) => Observation,

				Err(Text) => return Error(Text),
			}
		},

		Err(Text) => return Error(Text),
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
fn Run_Directory(State:&State, Context:&Context) -> PathBuf {

	Context.Runs_Directory().join(format!(
		"plan-{}",

		ProductionParity::Timestamp_For_File(&State.Generated_At)
	))
}

/// Runs the log locate step and stores its artifacts.
fn Locate_Log(
	Step:&Step,

	Context:&Context,

	State:&mut State,
) -> Result<Log::Summary, String> {

	let Options = Log::Locate::Options {
		Explicit_Path:Arg(Step, Context, "explicit_path").map(PathBuf::from),

		Logs_Directory:Arg(Step, Context, "logs_directory").map(PathBuf::from),
	};

	let Environment = Log::Locate::Environment::Current();

	let Located = Log::Locate::Fn(&Options, &Environment);

	let Summary = Log::Summarize(&Located);

	State.Located = Some(Located);

	State.Summary = Some(Summary.clone());

	Ok(Summary)
}

/// Executes one typed action.
fn Execute(Step:&Step, Context:&Context, State:&mut State) -> Outcome {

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

			let Port = Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port("cdp_port", 9229));

			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					Port,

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

			let Ready_Path = Arg(Step, Context, "ready_path");

			let Ready_Timeout =
				Millis(Step, Context, "ready_timeout_ms", 20000);

			let Deadline = Instant::now() + Ready_Timeout;

			let Name = Arg_Or(Step, Context, "name", &Step.ID);

			let mut Last = Value::Null;

			let mut Ready = Ready_Path.is_none();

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
					let Ready_Value = Assertion::Resolve_Path(&Last, Path_Text);

					if Ready_Value.as_ref().map(Is_Ready).unwrap_or(false) {
						Ready = true;

						break;
					}

					if Instant::now() >= Deadline {
						break;
					}

					std::thread::sleep(Duration::from_millis(300));

					continue;
				}

				break;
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

			let Port = Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port("repl_port", 5052));

			if State.Repl.is_none() {
				let mut Client = Adapter::REPL::Client::New(&Host, Port);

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

			let Port = Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port("repl_port", 5052));

			if State.Repl.is_none() {
				let mut Client = Adapter::REPL::Client::New(&Host, Port);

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

			let Port = Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port("cdp_port", 9229));

			if State.CDP.is_none() {
				match Adapter::CDP::Client::Connect(
					Port,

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

		Action::HTTPGet => {
			if Context.DryRun {
				return Skip(String::from("dry run: HTTP fetch suppressed"));
			}

			let URL = Arg_Or(Step, Context, "url", "");

			if URL.is_empty() {
				return Error(String::from("http-get needs a url argument"));
			}

			let Timeout = Millis(Step, Context, "timeout_ms", 5000);

			let Expected:u16 = Arg_Or(Step, Context, "expect_status", "200")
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
					let Detail = serde_json::to_string(&Summary)
						.unwrap_or_else(|_| String::from("{}"));

					Pass(Detail)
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

			let mut Mismatches:Vec<String> = Vec::new();

			let Expect_Present =
				Arg_Or(Step, Context, "expect_present", "true");

			if Expect_Present == "true" && !Summary.Present {
				Mismatches.push(String::from("expected a present log"));
			}

			if Expect_Present == "false" && Summary.Present {
				Mismatches.push(String::from("expected no log"));
			}

			let Compare =
				|Key:&str, Actual:usize, Mismatches:&mut Vec<String>| {
					if let Some(Expected) = Arg(Step, Context, Key) {
						let Expected_Number = Expected.parse::<usize>().ok();

						if Expected_Number != Some(Actual) {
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

			let Expected:Option<i32> =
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

		Action::FixtureWorkspace => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: fixture creation suppressed",
				));
			}

			let Root = Arg(Step, Context, "fixture_root")
				.map(PathBuf::from)
				.unwrap_or_else(|| {
					std::env::temp_dir().join("land-scenario-fixtures")
				});

			let Name = Arg_Or(Step, Context, "name", "workspace");

			match Fixture::Workspace::Create(&Root, &Name) {
				Ok(Workspace) => {
					let Detail = Workspace.Path().display().to_string();

					State.Fixtures.push(Workspace);

					Pass(Detail)
				},

				Err(Error_Text) => Error(Error_Text),
			}
		},

		Action::GitFixture => {
			if Context.DryRun {
				return Skip(String::from(
					"dry run: git fixture creation suppressed",
				));
			}

			let Root =
				Arg(Step, Context, "root").map(PathBuf::from).unwrap_or_else(
					|| std::env::temp_dir().join("land-scenario-git-fixtures"),
				);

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

			let mut Recent:Vec<Value> = Vec::new();

			for Record in &Snapshot.Recent {
				let Fields:serde_json::Map<String, Value> = Record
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

					let Observation_Name =
						Arg_Or(Step, Context, "observation", "environment");

					State.Observations.insert(
						Observation_Name,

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

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "package");

			State.Observations.insert(Observation_Name, Package.clone());

			State.Package = Some(Package);

			Pass(Detail)
		},

		Action::ParityExtension => {
			let Directory =
				Arg(Step, Context, "directory").unwrap_or_else(|| {
					Context.Extension_Source().display().to_string()
				});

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

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "extension");

			State.Observations.insert(Observation_Name, Evidence.clone());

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

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "planned-run");

			State.Observations.insert(Observation_Name, Planned.clone());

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

			let Require_Prettier =
				Arg_Or(Step, Context, "require_prettier", "true") != "false";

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
					Require_Prettier,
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

			let Output = Arg(Step, Context, "output")
				.filter(|Value| !Value.is_empty())
				.or_else(|| Context.Overrides.get("parity_output").cloned());

			if let Some(Output) = Output {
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

/// Bounds text to `Limit` characters.
fn Truncate_Text(Text:&str, Limit:usize) -> String {

	Text.chars().take(Limit).collect()
}

/// Resolves a built-in identifier or a TOML file path to a definition.
pub fn Resolve(Scenario:&str) -> Result<Definition, String> {

	if let Some(Text) = Builtin::Text(Scenario) {
		return Schema::Parse(Text);
	}

	let Path = Path::new(Scenario);

	if Path.is_file() {
		let Text = std::fs::read_to_string(Path)
			.map_err(|Error| format!("scenario {}: {Error}", Path.display()))?;

		return Schema::Parse(&Text);
	}

	Err(format!(
		"unknown scenario `{Scenario}`; built-in scenarios: {}",

		Builtin::Identifiers().join(", ")
	))
}

/// Runs one scenario to a finalized report.
pub fn Run(
	Land_Root:&Path,

	Scenario:&str,

	DryRun:bool,

	Overrides:&BTreeMap<String, String>,
) -> Result<Run_Result, String> {

	let Definition = Resolve(Scenario)?;

	let Context = Context::New(Land_Root, DryRun, Overrides.clone());

	let Started_At = Instant::now();

	let mut Report = Report::Create(&Definition, Definition.Metadata.clone());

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

					Other => Outcome,
				}
			} else {
				Outcome
			}
		};

		let Duration_Milliseconds = Step_Started.elapsed().as_millis() as u64;

		Report::Record(
			&mut Report,

			Step_Result {
				ID:Step.ID.clone(),

				Area:Step.Area.clone(),

				Title,

				Status:Outcome.Status,

				Duration_Milliseconds,

				Detail:Outcome.Detail,

				Error:Outcome.Error,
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

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
	time::{Duration, Instant},
};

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
