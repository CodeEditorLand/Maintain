//! # Test::Scenario::Adapter::Process: process launch and one-shot commands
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
//!   Stdout_Log, Stderr_Log, Grace)`: launches one long-lived child with an
//!   exclusive environment: `env_clear` removes the inherited parent
//!   environment first and exactly the given `Environment` entries are
//!   applied, so no parent variable (for example `Smoke`, `USER_DATA_PATH` or
//!   `DebugREPL`) reaches the child unless the caller put it in the map. The
//!   child also gets the explicit working directory and arguments,
//!   stdout/stderr are redirected to the given run-scoped log files when
//!   provided (null otherwise), an owned `Hosted::Platform::Process::Lease`
//!   (Windows kill-on-close job object; Unix process group) is attached and
//!   held in the process-wide `Hosted::Platform::Process::Registry` under
//!   `Name`.
//! - `Owned::Terminate`: releases the named lease (dropping it terminates the
//!   whole tree), waits for the direct child and falls back to
//!   `Hosted::Platform::Process::Terminate_Tree`; `Drop` calls it.
//! - `MUST` use the shared `Hosted` owners; this module declares no process
//!   cleanup of its own and never shells out to `taskkill`.
//!
//! ## Limits
//!
//! - Long-lived children use `std::process::Command` for the spawn handle and
//!   the `Hosted` lease for ownership; stdout/stderr are discarded unless the
//!   caller names run-scoped log files. The spawner never reads the parent
//!   environment or adds platform variables of its own: callers pass the
//!   complete map.
//! - A lease is in-process: another Maintain process is not coordinated here
//!   (the external Node lease remains the cross-process owner).

/// One completed one-shot command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Completed {
	/// Settlement label.
	pub Status:String,

	/// Exit code when the OS reported one.
	pub Exit_Code:Option<i32>,

	/// Whether the command exited with code 0.
	pub Success:bool,

	/// Bounded stdout text.
	pub Stdout:String,

	/// Bounded stderr text.
	pub Stderr:String,

	/// Wall time in milliseconds.
	pub Elapsed_Milliseconds:u64,
}

/// Runs one one-shot command through `Hosted::Process`.
pub fn Run(
	Program:&Path,

	Arguments:&[String],

	Working_Directory:Option<&Path>,

	Environment:&[(String, String)],

	Timeout:Option<Duration>,
) -> Result<Completed, String> {
	let mut Specification = Hosted::Process::Specification::New(Program);

	Specification.Arguments = Arguments.to_vec();

	Specification.WorkingDirectory =
		Working_Directory.map(|Path| Path.to_path_buf());

	Specification.Environment = Environment.to_vec();

	Specification.Timeout = Timeout;

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Error| format!("process {}: {Error}", Program.display()))?;

	let Status = match Outcome.Status {
		Hosted::Process::Status::Exited => "Exited",

		Hosted::Process::Status::TimedOut => "TimedOut",

		Hosted::Process::Status::Cancelled => "Cancelled",
	};

	Ok(Completed {
		Status:String::from(Status),

		Exit_Code:Outcome.ExitCode,

		Success:Outcome.Success,

		Stdout:Outcome.Stdout.Text(),

		Stderr:Outcome.Stderr.Text(),

		Elapsed_Milliseconds:Outcome.Elapsed.as_millis() as u64,
	})
}

/// One long-lived child held under a named `Hosted` lease.
pub struct Owned {
	Name:String,

	PID:u32,

	Grace:Duration,

	Child:std::process::Child,
}

impl Owned {
	/// Launches one long-lived child and attaches it to an owned lease.
	pub fn Spawn(
		Name:&str,

		Program:&Path,

		Arguments:&[String],

		Working_Directory:Option<&Path>,

		Environment:&[(String, String)],

		Stdout_Log:Option<&Path>,

		Stderr_Log:Option<&Path>,

		Grace:Duration,
	) -> Result<Self, String> {
		let mut Command = std::process::Command::new(Program);

		// Owned children receive exactly the explicit map: clear inherited
		// parent variables before applying it.
		Command.env_clear();

		Command.args(Arguments);

		if let Some(Directory) = Working_Directory {
			Command.current_dir(Directory);
		}

		for (Key, Value) in Environment {
			Command.env(Key, Value);
		}

		let Stdout = match Stdout_Log {
			Some(Path_Text) => {
				std::fs::File::create(Path_Text)
					.map(std::process::Stdio::from)
					.map_err(|Error| {
						format!("stdout log {}: {Error}", Path_Text.display())
					})?
			},

			None => std::process::Stdio::null(),
		};

		let Stderr = match Stderr_Log {
			Some(Path_Text) => {
				std::fs::File::create(Path_Text)
					.map(std::process::Stdio::from)
					.map_err(|Error| {
						format!("stderr log {}: {Error}", Path_Text.display())
					})?
			},

			None => std::process::Stdio::null(),
		};

		Command
			.stdin(std::process::Stdio::null())
			.stdout(Stdout)
			.stderr(Stderr);

		#[cfg(windows)]
		{
			use std::os::windows::process::CommandExt;

			const CREATE_NO_WINDOW:u32 = 0x0800_0000;

			Command.creation_flags(CREATE_NO_WINDOW);
		}

		let mut Child = Command.spawn().map_err(|Error| {
			format!("launch {}: {Error}", Program.display())
		})?;

		let PID = Child.id();

		let Lease = match Hosted::Platform::Process::Lease::Attach(
			PID,
			Hosted::Platform::Process::Policy::Owned,
			Grace,
		) {
			Ok(Lease) => Lease,

			Err(Error) => {
				let _ = Hosted::Platform::Process::Terminate_Tree(PID, Grace);

				let _ = Child.kill();

				let _ = Child.wait();

				return Err(format!("lease process {PID}: {Error}"));
			},
		};

		let _ = Hosted::Platform::Process::Registry::Hold(Name, Lease);

		Ok(Self { Name:Name.to_string(), PID, Grace, Child })
	}

	/// The leased process identifier.
	pub fn PID(&self) -> u32 { self.PID }

	/// The registry name of the lease.
	pub fn Name(&self) -> &str { &self.Name }

	/// Whether the leased process is still alive.
	pub fn Is_Alive(&self) -> bool {
		Hosted::Platform::Process::Is_Alive(self.PID)
	}

	/// Terminates the whole tree and waits for the direct child.
	pub fn Terminate(&mut self) {
		let _ = Hosted::Platform::Process::Registry::Release(&self.Name);

		for _ in 0..100 {
			match self.Child.try_wait() {
				Ok(Some(_)) => {
					return;
				},

				_ => std::thread::sleep(Duration::from_millis(20)),
			}
		}

		let _ = Hosted::Platform::Process::Terminate_Tree(self.PID, self.Grace);

		let _ = self.Child.kill();

		let _ = self.Child.wait();
	}
}

impl Drop for Owned {
	fn drop(&mut self) { self.Terminate(); }
}

/// Whether a process is currently alive, through the shared owner.
pub fn Is_Alive(PID:u32) -> bool { Hosted::Platform::Process::Is_Alive(PID) }

use std::{path::Path, time::Duration};
