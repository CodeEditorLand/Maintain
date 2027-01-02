//! # Scenario::Adapter::Process: process launch and one-shot commands
//!
//! ## Contract
//!
//! - `Completed`: status label (`Exited`, `TimedOut`, `Cancelled`), exit code,
//!   success flag, bounded stdout/stderr text and elapsed milliseconds.
//! - `Run(Program, Arguments, Working_Directory, Environment, Timeout)`: runs
//!   one one-shot command through `Hosted::Process::Run::Block`, which owns the
//!   deadline, bounded capture and whole-tree termination. The specification
//!   keeps `ClearEnvironment = false`, so `Environment` entries are added to
//!   the inherited parent environment (one-shot Git fixtures and scenario
//!   `process-run` steps rely on that additive behavior).
//! - `Owned::Spawn(Name, Program, Arguments, Working_Directory, Environment,
//!   Stdout_Log, Stderr_Log, Grace)`: launches one long-lived child through
//!   `Hosted::Process::Spawn::Live` with an owned lease (Windows kill-on-close
//!   job object; Unix process group), an exclusive environment
//!   (`ClearEnvironment` removes the inherited parent environment first and
//!   exactly the given `Environment` entries are applied, so no parent variable
//!   (for example `Smoke`, `USER_DATA_PATH` or `DebugREPL`) reaches the child
//!   unless the caller put it in the map), the explicit working directory and
//!   arguments, and the given `Grace` as the tree kill grace. stdout/stderr are
//!   redirected to the given run-scoped log files when provided through
//!   `Hosted::Execution::Spawn::Thread` log pumps (null otherwise).
//! - `Owned::Terminate`: terminates the owned tree through
//!   `Hosted::Process::Child::Child::Terminate`, polls `Child::Try_Wait` until the
//!   direct child settles and joins the log pumps; `Drop` calls it.
//! - `MUST` use the shared `Hosted` owners; this module declares no process
//!   cleanup of its own and never shells out to `taskkill`.
//!
//! ## Limits
//!
//! - Long-lived children are spawned and owned by `Hosted::Process`
//!   (`Spawn::Live` plus `Child`); stdout/stderr are discarded unless the
//!   caller names run-scoped log files. The spawner never reads the parent
//!   environment or adds platform variables of its own: callers pass the
//!   complete map.
//! - A lease is in-process: another Maintain process is not coordinated here
//!   (the external Node lease remains the cross-process owner).

/// One completed one-shot command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completed {
	/// Settlement label.
	pub Status: String,

	/// Exit code when the OS reported one.
	pub Exit_Code: Option<i32>,

	/// Whether the command exited with code 0.
	pub Success: bool,

	/// Bounded stdout text.
	pub Stdout: String,

	/// Bounded stderr text.
	pub Stderr: String,

	/// Wall time in milliseconds.
	pub Elapsed_Milliseconds: u64,
}

/// Runs one one-shot command through `Hosted::Process`.
pub fn Run(
	Program: &Path,

	Arguments: &[String],

	Working_Directory: Option<&Path>,

	Environment: &[(String, String)],

	Timeout: Option<Duration>,
) -> Result<Completed, String> {
	let mut Specification = Hosted::Process::Specification::Specification::New(Program);

	Specification.Arguments = Arguments.to_vec();

	Specification.WorkingDirectory =
		Working_Directory.map(|Path| Path.to_path_buf());

	Specification.Environment = Environment.to_vec();

	Specification.Timeout = Timeout;

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Error| format!("process {}: {Error}", Program.display()))?;

	let Status = match Outcome.Status {
		Hosted::Process::Status::Status::Exited => "Exited",

		Hosted::Process::Status::Status::TimedOut => "TimedOut",

		Hosted::Process::Status::Status::Cancelled => "Cancelled",
	};

	Ok(Completed {
		Status: String::from(Status),

		Exit_Code: Outcome.ExitCode,

		Success: Outcome.Success,

		Stdout: Outcome.Stdout.Text(),

		Stderr: Outcome.Stderr.Text(),

		Elapsed_Milliseconds: Outcome.Elapsed.as_millis() as u64,
	})
}

/// One long-lived child held under a `Hosted::Process` owned lease.
pub struct Owned {
	Name: String,

	PID: u32,

	Child: Hosted::Process::Child::Child,

	Log_Threads: Vec<std::thread::JoinHandle<()>>,
}

impl Owned {
	/// Launches one long-lived child and attaches it to an owned lease.
	pub fn Spawn(
		Name: &str,

		Program: &Path,

		Arguments: &[String],

		Working_Directory: Option<&Path>,

		Environment: &[(String, String)],

		Stdout_Log: Option<&Path>,

		Stderr_Log: Option<&Path>,

		Grace: Duration,
	) -> Result<Self, String> {
		let Stdout_File = match Stdout_Log {
			Some(Path_Text) => {
				Some(std::fs::File::create(Path_Text).map_err(|Error| {
					format!("stdout log {}: {Error}", Path_Text.display())
				})?)
			},

			None => None,
		};

		let Stderr_File = match Stderr_Log {
			Some(Path_Text) => {
				Some(std::fs::File::create(Path_Text).map_err(|Error| {
					format!("stderr log {}: {Error}", Path_Text.display())
				})?)
			},

			None => None,
		};

		let mut Specification = Hosted::Process::Specification::Specification::New(Program);

		Specification.Arguments = Arguments.to_vec();

		Specification.WorkingDirectory =
			Working_Directory.map(|Path| Path.to_path_buf());

		// Owned children receive exactly the explicit map: clear inherited
		// parent variables before applying it.
		Specification.ClearEnvironment = true;

		Specification.Environment = Environment.to_vec();

		Specification.Stdin = Hosted::Process::Stdin::Stdin::Null;

		Specification.Stdout = if Stdout_File.is_some() {
			Hosted::Process::Output::Output::Capture
		} else {
			Hosted::Process::Output::Output::Null
		};

		Specification.Stderr = if Stderr_File.is_some() {
			Hosted::Process::Output::Output::Capture
		} else {
			Hosted::Process::Output::Output::Null
		};

		Specification.KillGrace = Grace;

		let mut Child = Hosted::Process::Spawn::Live(
			&Specification,
			Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
			None,
		)
		.map_err(|Error| format!("launch {}: {Error}", Program.display()))?;

		let PID = Child.PID();

		let mut Log_Threads: Vec<std::thread::JoinHandle<()>> = Vec::new();

		if let Some(File) = Stdout_File {
			let Some(Pipe) = Child.Take_Stdout() else {
				Child.Terminate();

				return Err(String::from("stdout log pipe unavailable"));
			};

			let mut File = File;

			let mut Pipe = Pipe;

			match Hosted::Execution::Spawn::Thread(
				"scenario-process-log",
				0,
				move || {
					let _ = std::io::copy(&mut Pipe, &mut File);
				},
			) {
				Ok(Thread) => Log_Threads.push(Thread),

				Err(Error) => {
					Child.Terminate();

					return Err(format!("stdout log pump: {Error}"));
				},
			}
		}

		if let Some(File) = Stderr_File {
			let Some(Pipe) = Child.Take_Stderr() else {
				Child.Terminate();

				return Err(String::from("stderr log pipe unavailable"));
			};

			let mut File = File;

			let mut Pipe = Pipe;

			match Hosted::Execution::Spawn::Thread(
				"scenario-process-log",
				0,
				move || {
					let _ = std::io::copy(&mut Pipe, &mut File);
				},
			) {
				Ok(Thread) => Log_Threads.push(Thread),

				Err(Error) => {
					Child.Terminate();

					return Err(format!("stderr log pump: {Error}"));
				},
			}
		}

		Ok(Self { Name: Name.to_string(), PID, Child, Log_Threads })
	}

	/// The leased process identifier.
	pub fn PID(&self) -> u32 { self.PID }

	/// The caller's lease label.
	pub fn Name(&self) -> &str { &self.Name }

	/// Whether the leased process is still alive.
	pub fn Is_Alive(&self) -> bool {
		Hosted::Platform::Process::Native::Is_Alive::Fn(self.PID)
	}

	/// Terminates the whole tree and waits for the direct child.
	pub fn Terminate(&mut self) {
		self.Child.Terminate();

		for _ in 0..100 {
			match self.Child.Try_Wait() {
				Ok(Some(_)) => {
					break;
				},

				_ => std::thread::sleep(Duration::from_millis(20)),
			}
		}

		for Thread in self.Log_Threads.drain(..) {
			let _ = Thread.join();
		}
	}
}

impl Drop for Owned {
	fn drop(&mut self) { self.Terminate(); }
}

/// Whether a process is currently alive, through the shared owner.
pub fn Is_Alive(PID: u32) -> bool {
	Hosted::Platform::Process::Native::Is_Alive::Fn(PID)
}

/// Validates one Completed row: Status is required.
pub fn Validate_Completed(Body: &Completed) -> Result<(), String> {
	if Body.Status.trim().is_empty() {
		return Err(String::from("ScenarioCompleted: Status is required"));
	}

	Ok(())
}

// Canonical ScenarioCompleted Container kind (`Body = Completed`).
Carrier::Define_Container_Kind!(
	CompletedKind,
	"ScenarioCompleted",
	Completed,
	Columns = [
		"Status",
		"Exit_Code",
		"Success",
		"Stdout",
		"Stderr",
		"Elapsed_Milliseconds"
	],
	Validate = Validate_Completed
);

/// Canonical Container row for one Completed.
pub type CompletedContainer = Carrier::Row<CompletedKind>;

impl Completed {
	/// Wraps this Completed row as one canonical Container row.
	pub fn As_Container(&self) -> CompletedContainer {
		CompletedContainer::From_Body(
			format!("ScenarioCompleted:{}", self.Status),
			self.clone(),
		)
	}
}

use std::{path::Path, time::Duration};
