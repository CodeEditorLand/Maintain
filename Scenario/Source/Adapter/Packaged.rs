//! # Scenario::Adapter::Packaged: launch the packaged Mountain app for one scenario
//!
//! ## Contract
//!
//! - `Request`: the packaged app directory, workspace, optional Lodge extension
//!   snapshot root and mode, loopback host and ports, optional run-scoped log
//!   files, the ready timeout and the process grace.
//! - `Launch(Request) -> Result<Launched, String>`: inspects the package,
//!   leases the CDP and DebugREPL ports through `Fixture::Lease`, builds and
//!   validates the conformance launch environment through
//!   `ProductionParity::Environment::Build_For(Conformance, ...)`, composes the
//!   child environment as that validated map plus the documented
//!   `ProductionParity::Environment::Platform` runtime baseline through
//!   `Environment::Compose`, spawns `<package>/app/Mountain.exe` through
//!   `Adapter::Process::Owned::Spawn` (which clears the inherited parent
//!   environment, applies exactly that composed map and records the owned PID
//!   under the shared `Hosted::Platform::Process::Registry`), waits for the
//!   DebugREPL to report ready and for the CDP page target, and returns the
//!   launch evidence.
//! - `Launched`: the PID, package directory, executable path and SHA-256,
//!   workspace, extension root, ports, `Launch_Executed = true`, the launch
//!   environment and its validation gate; the owned child receives that
//!   validated Land launch map plus the documented platform runtime baseline.
//!   `Terminate` stops the owned process tree through the shared `Hosted`
//!   owner.
//! - `MUST` delegate process ownership to `Adapter::Process::Owned` and port
//!   safety to `Fixture::Lease`; this module declares no kill or identity logic
//!   of its own.
//!
//! ## Limits
//!
//! - The packaged app is expected to be a debug build with the `DebugREPL`
//!   feature and `CdpPort` support; release builds without those gates fail the
//!   readiness wait instead of silently attaching.

/// Inputs for one packaged launch.
#[derive(Clone, Debug)]
pub struct Request {
	/// Lease registry name of the owned process.
	pub Name:String,

	/// Packaged app directory containing `app/Mountain.exe` and `BUILD.json`.
	pub Package_Directory:PathBuf,

	/// Workspace the app opens through `Open`.
	pub Workspace:PathBuf,

	/// Extension snapshot root passed through `Lodge` in snapshot mode.
	pub Extension_Root:Option<PathBuf>,

	/// `snapshot` or `live` extension mode.
	pub Extension_Mode:String,

	/// Loopback host for CDP and DebugREPL.
	pub Host:String,

	/// Leased WebView2 CDP remote-debugging port (`CdpPort`; the runner
	/// defaults it to `Common::Generated::Endpoint::WebView2CDP_DefaultPort`).
	pub CDP_Port:u16,

	/// Leased DebugREPL TCP port.
	pub REPL_Port:u16,

	/// Optional run-scoped stdout log.
	pub Stdout_Log:Option<PathBuf>,

	/// Optional run-scoped stderr log.
	pub Stderr_Log:Option<PathBuf>,

	/// Bound on the DebugREPL and CDP readiness waits.
	pub Ready_Timeout:Duration,

	/// Grace for process-tree termination.
	pub Grace:Duration,
}

/// One launched packaged app owned by the scenario run.
#[derive(Clone)]
pub struct Launched {
	/// Owned process identifier.
	pub PID:u32,

	/// Resolved package directory.
	pub Package_Directory:PathBuf,

	/// Resolved `app/Mountain.exe` path.
	pub Executable_Path:PathBuf,

	/// Executable SHA-256 recorded by `ProductionParity::Inspect_Package`.
	pub Executable_SHA256:Option<String>,

	/// Workspace passed through `Open`.
	pub Workspace:PathBuf,

	/// Extension snapshot root passed through `Lodge`, when any.
	pub Extension_Root:Option<PathBuf>,

	/// Leased CDP port.
	pub CDP_Port:u16,

	/// Leased DebugREPL port.
	pub REPL_Port:u16,

	/// Whether this adapter executed the launch (`true` for every `Launched`).
	pub Launch_Executed:bool,

	/// The validated Land launch environment; the child also receives the
	/// documented `Environment::Platform` runtime baseline.
	pub Environment:BBTreeMap<String, String>,

	/// The conformance validation gate over `Environment`.
	pub Validation:Environment::Gate,

	Port_Lease:Fixture::Lease,

	Owned:Process::Owned,
}

impl Launched {
	/// The leased CDP and DebugREPL ports.
	pub fn Ports(&self) -> &[u16] { self.Port_Lease.Ports() }

	/// Whether the owned process is still alive.
	pub fn Is_Alive(&self) -> bool { self.Owned.Is_Alive() }

	/// Terminates the owned process tree through the shared `Hosted` owner.
	pub fn Terminate(&mut self) { self.Owned.Terminate(); }
}

/// Launches the packaged Mountain app and waits for its control planes.
pub fn Launch(Request:&Request) -> Result<Launched, String> {
	let Package = ProductionParity::Inspect_Package(&Request.Package_Directory);

	let Executable_Text = Package
		.get("executablePath")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	if Executable_Text.is_empty() || !Path::new(&Executable_Text).is_file() {
		return Err(format!(
			"packaged Mountain executable missing under {}",
			Request.Package_Directory.display()
		));
	}

	if !Request.Workspace.is_dir() {
		return Err(format!(
			"packaged launch workspace {} is not a directory",
			Request.Workspace.display()
		));
	}

	let Package_Directory = Package
		.get("directory")
		.and_then(Value::as_str)
		.map(PathBuf::from)
		.unwrap_or_else(|| Request.Package_Directory.clone());

	let Executable_Path = PathBuf::from(&Executable_Text);

	let Executable_SHA256 = Package
		.get("executableSHA256")
		.and_then(Value::as_str)
		.map(str::to_string);

	let Port_Lease = Fixture::Lease::Acquire(
		&format!("{}-ports", Request.Name),
		&[Request.CDP_Port, Request.REPL_Port],
	)?;

	let Workspace_Text = Request.Workspace.display().to_string();

	let Extension_Text = Request
		.Extension_Root
		.as_ref()
		.map(|Value| Value.display().to_string());

	let Launch_Environment = Environment::Build_For(
		Environment::Profile::Conformance,
		&Workspace_Text,
		Extension_Text.as_deref(),
		&Request.Extension_Mode,
		Some(Environment::Ports {
			CDP:Request.CDP_Port,

			REPL:Request.REPL_Port,
		}),
	)?;

	let Validation = Environment::Validate_For(
		Environment::Profile::Conformance,
		&Launch_Environment,
		&Request.Extension_Mode,
	);

	if !Validation.Pass {
		return Err(format!(
			"conformance launch environment failed validation: {}",
			Validation.Failed.join(", ")
		));
	}

	let Child_Environment = Environment::Compose(&Launch_Environment);

	let Entries:Vec<(String, String)> = Child_Environment
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	let Owned = Process::Owned::Spawn(
		&Request.Name,
		&Executable_Path,
		&[],
		Some(&Package_Directory),
		&Entries,
		Request.Stdout_Log.as_deref(),
		Request.Stderr_Log.as_deref(),
		Request.Grace,
	)?;

	let mut REPL_Client = REPL::Client::New(&Request.Host, Request.REPL_Port);

	let Connect_Deadline = Instant::now() + Request.Ready_Timeout;

	let mut Connected = false;

	let mut Last_Error = String::from("DebugREPL not reachable");

	while Instant::now() < Connect_Deadline {
		match REPL_Client.Connect(Duration::from_millis(2000)) {
			Ok(()) => {
				Connected = true;

				break;
			},

			Err(Error) => {
				Last_Error = Error;

				std::thread::sleep(Duration::from_millis(300));
			},
		}
	}

	if !Connected {
		return Err(format!(
			"packaged DebugREPL did not accept connections on {}:{}: {}",
			Request.Host, Request.REPL_Port, Last_Error
		));
	}

	if let Err(Error) = REPL_Client.Wait_Until_Ready(Request.Ready_Timeout) {
		REPL_Client.Close();

		return Err(Error);
	}

	REPL_Client.Close();

	if let Err(Error) = CDP::Wait_For_Target(
		&Request.Host,
		Request.CDP_Port,
		Request.Ready_Timeout,
		Duration::from_millis(400),
	) {
		return Err(format!(
			"packaged CDP page target did not appear on {}:{}: {}",
			Request.Host, Request.CDP_Port, Error
		));
	}

	Ok(Launched {
		PID:Owned.PID(),

		Package_Directory,

		Executable_Path,

		Executable_SHA256,

		Workspace:Request.Workspace.clone(),

		Extension_Root:Request.Extension_Root.clone(),

		CDP_Port:Request.CDP_Port,

		REPL_Port:Request.REPL_Port,

		Launch_Executed:true,

		Environment:Launch_Environment,

		Validation,

		Port_Lease,

		Owned,
	})
}


/// Validates one Request row: Name is required.
pub fn Validate_Request(Body:&Request) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("ScenarioRequest: Name is required"));
	}

	Ok(())
}

/// Canonical ScenarioRequest Container kind (`Body = Request`).
Carrier::Define_Container_Kind!(
	RequestKind,
	"ScenarioRequest",
	Request,
	Columns = ["Name", "Package_Directory", "Workspace", "Extension_Root", "Extension_Mode", "Host", "CDP_Port", "REPL_Port", "Stdout_Log", "Stderr_Log", "Ready_Timeout", "Grace"],
	Validate = Validate_Request
);
/// Canonical Container row for one Request.
pub type RequestContainer = Carrier::Row<RequestKind>;

impl Request {
	/// Wraps this Request row as one canonical Container row.
	pub fn As_Container(&self) -> RequestContainer {
		RequestContainer::From_Body(format!("ScenarioRequest:{}", self.Name), self.clone())
	}
}

/// Canonical ScenarioLaunched Container kind (`Body = Launched`).
Carrier::Define_Container_Kind!(
	LaunchedKind,
	"ScenarioLaunched",
	Launched,
	Columns = ["PID", "Package_Directory", "Executable_Path", "Executable_SHA256", "Workspace", "Extension_Root", "CDP_Port", "REPL_Port", "Launch_Executed", "Environment", "Validation", "Port_Lease", "Owned"]
);
/// Canonical Container row for one Launched.
pub type LaunchedContainer = Carrier::Row<LaunchedKind>;

impl Launched {
	/// Wraps this Launched row as one canonical Container row.
	pub fn As_Container(&self) -> LaunchedContainer {
		LaunchedContainer::From_Body(format!("ScenarioLaunched:{}", self.PID), self.clone())
	}
}

use std::{
	path::{Path, PathBuf},
	time::{Duration, Instant},
};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use super::{
	super::{Fixture, ProductionParity, ProductionParity::Environment},
	CDP,
	Process,
	REPL,
};