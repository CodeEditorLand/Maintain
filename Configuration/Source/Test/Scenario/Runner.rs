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

	Leases:Vec<Fixture::Lease>,

	Artifacts:BTreeMap<String, Value>,
}

impl State {
	fn New(Generated_At:String) -> Self {
		Self {
			Generated_At,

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

			Leases:Vec::new(),

			Artifacts:BTreeMap::new(),
		}
	}

	/// Releases every resource in reverse acquisition order.
	fn Cleanup(&mut self) {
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

			let Some(Client) = State.Repl.as_mut() else {
				return Error(String::from("REPL client unavailable"));
			};

			match Client.Request_Text(&Payload, Timeout) {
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

					if Matched { Pass(Detail) } else { Fail(Detail) }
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

			let Some(Client) = State.Repl.as_mut() else {
				return Error(String::from("REPL client unavailable"));
			};

			match Client.Evaluate(&JavaScript, Timeout) {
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

					if Matched { Pass(Detail) } else { Fail(Detail) }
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

			let Some(Client) = State.CDP.as_mut() else {
				return Error(String::from("CDP client unavailable"));
			};

			match Client.Evaluate(&Expression, Timeout) {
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

					if Matched { Pass(Detail) } else { Fail(Detail) }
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

					if Fetched.Status == Expected {
						Pass(Detail)
					} else {
						Fail(Detail)
					}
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

			if Mismatches.is_empty() {
				Pass(Detail)
			} else {
				Fail(format!("{}; {Detail}", Mismatches.join("; ")))
			}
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

			match Adapter::Process::Run(
				Path::new(&Program),
				&Arguments,
				Working.as_deref(),
				&[],
				Timeout,
			) {
				Ok(Completed) => {
					let Detail = format!(
						"status={} exitCode={} stdout={} stderr={}",
						Completed.Status,
						Completed
							.Exit_Code
							.map(|Code| Code.to_string())
							.unwrap_or_else(|| String::from("none")),
						Truncate_Text(&Completed.Stdout, 300),
						Truncate_Text(&Completed.Stderr, 300)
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

			match Adapter::Process::Owned::Spawn(
				&Name,
				Path::new(&Program),
				&Arguments,
				Working.as_deref(),
				&[],
				Grace,
			) {
				Ok(Owned) => {
					let Detail = format!("name={Name} pid={}", Owned.PID());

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
						"pass": Gate.Pass,
						"failed": Gate.Failed,
					}))
					.unwrap_or_else(|_| String::from("{}"));

					let Passed = Gate.Pass;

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
				"directory": Package.get("directory"),
				"executableExists": Package.get("executableExists"),
				"builtinGitPresent": Package.get("builtinGitPresent"),
			}))
			.unwrap_or_else(|_| String::from("{}"));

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
				"runDirectory": Run_Dir.display().to_string(),
				"workspacePath": Workspace.display().to_string(),
				"activeFilePath": Active.display().to_string(),
				"modifiedFile": Modified,
				"untrackedFile": Untracked,
				"expectedChangedFiles": [Modified_Name, Untracked_Name],
				"effectiveExtensionRoot": Effective,
				"extensionMode": Mode,
				"extensionSnapshotRequired": Snapshot,
			});

			let Detail = Planned.to_string();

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
								"path": Located.Candidates.first(),
								"exists": false,
							})
						},
					}
				},

				None => Value::Null,
			};

			let Validation_Pass =
				State.Gate.as_ref().map(|Gate| Gate.Pass).unwrap_or(false);

			let Report_Value = serde_json::json!({
				"schema": ProductionParity::SCHEMA,
				"lane": ProductionParity::LANE,
				"mode": "plan",
				"generatedAt": Generated_At,
				"launchExecuted": false,
				"package": State.Package.clone().unwrap_or(Value::Null),
				"extensionSource": State.Extensions.clone().unwrap_or(Value::Null),
				"plannedRun": State.Planned_Run.clone().unwrap_or(Value::Null),
				"launchEnvironment": Environment,
				"launchEnvironmentValidation": Validation,
				"extensionHostLog": Extension_Host_Log,
				"gate": {
					"pass": Value::Null,
					"note": "Plan only: no Mountain.exe was launched, no user state was touched, and no gate was evaluated. Run --launch for a real gate report.",
				},
				"limitations": ProductionParity::Limitations(),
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
				"schema={} launchExecuted=false validationPass={}",
				ProductionParity::SCHEMA,
				Validation_Pass
			);

			if Validation_Pass { Pass(Detail) } else { Fail(Detail) }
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

	let mut State = State::New(Report.Generated_At.clone());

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
	Builtin,
	Fixture,
	Log,
	Model::{Action, Definition, Status, Step},
	ProductionParity,
	Report,
	Report::{Step_Result, Timestamp},
	Schema,
};
