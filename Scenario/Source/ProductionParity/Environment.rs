//! # Scenario::ProductionParity::Environment: the launch environment contract
//!
//! ## Contract
//!
//! - `Build(Workspace_Path, Extension_Root, Extension_Mode) -> Result<Map,
//!   String>`: builds the ONLY Land launch environment the production-parity
//!   lane forwards to the app: `Open` always, and `Lodge` only in `snapshot`
//!   extension mode. The map is a closed vocabulary and is never merged with
//!   the parent environment.
//! - `Validate(Map, Extension_Mode) -> Gate`: checks the map against the
//!   forbidden synthetic/isolation keys and the allowed key set, returning
//!   `Pass`, the failed check names in check order and each check's boolean.
//! - `Profile`: the lane vocabulary. `ProductionParity` keeps the original
//!   `FORBIDDEN`/`ALLOWED` tables unchanged; `Conformance` additionally allows
//!   `CdpPort` (the `Common::Endpoint::Table` `WebView2CDP` override),
//!   `DebugREPL` and `DebugREPLPort` for a packaged launch.
//! - `Build_For(Profile, Workspace, Extension_Root, Mode, Ports)` and
//!   `Validate_For(Profile, Map, Mode)`: the one owner for both launch
//!   vocabularies; `Build`/`Validate` are the production-parity wrappers.
//! - `FORBIDDEN`, `ALLOWED`, `CONFORMANCE_FORBIDDEN` and `CONFORMANCE_ALLOWED`:
//!   the closed key vocabularies; the validator reads these tables and nothing
//!   else.
//! - `Platform() -> Map` and `Compose(Launch_Map) -> Map`: the documented
//!   platform runtime baseline that a packaged child needs now that
//!   `Adapter::Process::Owned::Spawn` clears the inherited environment.
//!   `Platform` reads only `PLATFORM_KEYS` and omits variables absent from the
//!   parent; `Compose` overlays the validated launch map over that baseline, so
//!   the launch map wins and no platform key can add a forbidden or unexpected
//!   launch key.
//! - `PLATFORM_KEYS`: the closed platform runtime allowlist: `PATH`, `HOME`,
//!   `TMPDIR`, `USER`, `LANG` and `LC_ALL` for POSIX runtime lookup and locale,
//!   plus the Windows loader, shell, profile and temporary-directory variables
//!   (`SystemRoot`, `WINDIR`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `TEMP`,
//!   `TMP`, `COMSPEC`, `PATHEXT`, `PROGRAMFILES`, `PROGRAMFILES(X86)`,
//!   `PROGRAMDATA`, `HOMEDRIVE`, `HOMEPATH`). None of these keys is in
//!   `FORBIDDEN` or `CONFORMANCE_FORBIDDEN`.
//! - `MUST` stay dependency-free (`std` only) so the contract can be tested
//!   against the Node `validateLaunchEnvironment` selftest from an extracted
//!   harness.
//!
//! ## Limits
//!
//! - Pure data validation; it launches nothing and touches no file. `Platform`
//!   reads the current process environment through `std` only, because this
//!   module `MUST` stay dependency-free for the extracted Node selftest.

/// Environment keys that would make a run synthetic or isolated.
pub const FORBIDDEN: [&str; 15] = [
	"Smoke",
	"VSCODE_SMOKE_TEST_DRIVER",
	"USER_DATA_PATH",
	"LAND_TAURI_DISABLE_LODGE",
	"DebugREPL",
	"DebugREPLPort",
	"MountainSingleInstance",
	"LandTestMode",
	"Probe",
	"DisableExtensions",
	"Skip",
	"Extend",
	"Ship",
	"VSCODE_TEST",
	"ELECTRON_RUN_AS_NODE",
];

/// Environment keys the parity lane may forward.
pub const ALLOWED: [&str; 2] = ["Open", "Lodge"];

/// Launch profile selecting the closed environment vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
	/// Production-parity lane: only `Open` and `Lodge`.
	ProductionParity,

	/// Packaged conformance lane: adds the loopback CDP and DebugREPL keys.
	Conformance,
}

impl Profile {
	/// Stable profile label recorded in reports.
	pub fn Label(&self) -> &'static str {
		match self {
			Self::ProductionParity => "production-parity",

			Self::Conformance => "conformance",
		}
	}
}

/// Environment keys the conformance lane may forward.
pub const CONFORMANCE_ALLOWED: [&str; 5] =
	["Open", "Lodge", "CdpPort", "DebugREPL", "DebugREPLPort"];

/// Environment keys forbidden in the conformance lane: the parity list minus
/// the two conformance-allowed DebugREPL keys.
pub const CONFORMANCE_FORBIDDEN: [&str; 13] = [
	"Smoke",
	"VSCODE_SMOKE_TEST_DRIVER",
	"USER_DATA_PATH",
	"LAND_TAURI_DISABLE_LODGE",
	"MountainSingleInstance",
	"LandTestMode",
	"Probe",
	"DisableExtensions",
	"Skip",
	"Extend",
	"Ship",
	"VSCODE_TEST",
	"ELECTRON_RUN_AS_NODE",
];

/// Platform runtime variables a packaged launch needs besides the validated
/// launch map. Missing parent variables are omitted.
pub const PLATFORM_KEYS: [&str; 20] = [
	"PATH",
	"HOME",
	"TMPDIR",
	"USER",
	"LANG",
	"LC_ALL",
	"SystemRoot",
	"WINDIR",
	"USERPROFILE",
	"APPDATA",
	"LOCALAPPDATA",
	"TEMP",
	"TMP",
	"COMSPEC",
	"PATHEXT",
	"PROGRAMFILES",
	"PROGRAMFILES(X86)",
	"PROGRAMDATA",
	"HOMEDRIVE",
	"HOMEPATH",
];

/// The two loopback ports a conformance launch leases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ports {
	/// CDP remote-debugging port (`CdpPort`).
	pub CDP: u16,

	/// DebugREPL TCP port (`DebugREPLPort`).
	pub REPL: u16,
}

/// One validation outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
	/// Whether every check passed.
	pub Pass: bool,

	/// Failed check names in check order.
	pub Failed: Vec<String>,

	/// Every check name with its boolean outcome, in check order.
	pub Checks: Vec<(String, bool)>,

	/// Environment keys present, in sorted order.
	pub Keys: Vec<String>,

	/// Forbidden keys present.
	pub Forbidden_Keys_Present: Vec<String>,

	/// Keys outside the allowed set.
	pub Unexpected_Keys: Vec<String>,
}

/// Builds the launch environment for one profile.
pub fn Build_For(
	Lane: Profile,

	Workspace_Path: &str,

	Extension_Root: Option<&str>,

	Extension_Mode: &str,

	Port_Assignment: Option<Ports>,
) -> Result<BBTreeMap<String, String>, String> {
	if Workspace_Path.is_empty() {
		return Err(String::from("workspacePath is required"));
	}

	if !matches!(Extension_Mode, "snapshot" | "live") {
		return Err(format!("unsupported extensionMode: {Extension_Mode}"));
	}

	let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

	Environment.insert(String::from("Open"), Workspace_Path.to_string());

	if Extension_Mode == "snapshot" {
		let Some(Root) = Extension_Root.filter(|Value| !Value.is_empty())
		else {
			return Err(String::from(
				"extensionRoot is required in snapshot mode",
			));
		};

		Environment.insert(String::from("Lodge"), Root.to_string());
	}

	if Lane == Profile::Conformance {
		let Some(Assigned) = Port_Assignment else {
			return Err(String::from(
				"conformance profile requires the CDP and DebugREPL ports",
			));
		};

		if Assigned.CDP == 0
			|| Assigned.REPL == 0
			|| Assigned.CDP == Assigned.REPL
		{
			return Err(format!(
				"invalid conformance ports: cdp={} repl={}",
				Assigned.CDP, Assigned.REPL
			));
		}

		Environment.insert(String::from("CdpPort"), Assigned.CDP.to_string());

		Environment.insert(String::from("DebugREPL"), String::from("1"));

		Environment
			.insert(String::from("DebugREPLPort"), Assigned.REPL.to_string());
	}

	Ok(Environment)
}

/// Builds the production-parity launch environment.
pub fn Build(
	Workspace_Path: &str,

	Extension_Root: Option<&str>,

	Extension_Mode: &str,
) -> Result<BBTreeMap<String, String>, String> {
	Build_For(
		Profile::ProductionParity,
		Workspace_Path,
		Extension_Root,
		Extension_Mode,
		None,
	)
}

/// Validates one launch environment against the profile's closed vocabulary.
pub fn Validate_For(
	Lane: Profile,

	Environment: &BBTreeMap<String, String>,

	Extension_Mode: &str,
) -> Gate {
	let (Allowed, Forbidden): (&[&str], &[&str]) = match Lane {
		Profile::ProductionParity => (&ALLOWED[..], &FORBIDDEN[..]),

		Profile::Conformance => {
			(&CONFORMANCE_ALLOWED[..], &CONFORMANCE_FORBIDDEN[..])
		},
	};

	let Keys: Vec<String> = Environment.keys().cloned().collect();

	let Forbidden_Present: Vec<String> = Keys
		.iter()
		.filter(|Key| Forbidden.contains(&Key.as_str()))
		.cloned()
		.collect();

	let Unexpected: Vec<String> = Keys
		.iter()
		.filter(|Key| !Allowed.contains(&Key.as_str()))
		.cloned()
		.collect();

	let Has = |Name: &str| Keys.iter().any(|Key| Key == Name);

	let Non_Empty = |Name: &str| {
		Environment.get(Name).map(|Value| !Value.is_empty()).unwrap_or(false)
	};

	let Is_Snapshot = Extension_Mode == "snapshot";

	let Override_Keys = [
		"Smoke",
		"VSCODE_SMOKE_TEST_DRIVER",
		"USER_DATA_PATH",
		"LAND_TAURI_DISABLE_LODGE",
		"Lodge",
	];

	let Override_Present: Vec<String> = Forbidden_Present
		.iter()
		.filter(|Key| !Override_Keys.contains(&Key.as_str()))
		.cloned()
		.collect();

	let mut Checks: Vec<(String, bool)> = Vec::new();

	Checks.push((
		String::from("noSyntheticSmokeDriver"),
		!Has("Smoke") && !Has("VSCODE_SMOKE_TEST_DRIVER"),
	));

	Checks.push((String::from("noIsolatedUserData"), !Has("USER_DATA_PATH")));

	Checks.push((
		String::from("noDisabledLodgeEscapeHatch"),
		!Has("LAND_TAURI_DISABLE_LODGE"),
	));

	Checks.push((
		String::from("noDebugREPLOrTestOverrides"),
		Override_Present.is_empty(),
	));

	Checks
		.push((String::from("noForbiddenKeys"), Forbidden_Present.is_empty()));

	Checks.push((String::from("noUnexpectedKeys"), Unexpected.is_empty()));

	Checks.push((String::from("workspaceOpenPresent"), Non_Empty("Open")));

	Checks.push((
		String::from("lodgeOnlyForSnapshot"),
		if Is_Snapshot { Non_Empty("Lodge") } else { !Has("Lodge") },
	));

	Checks.push((
		String::from("lodgeIsNotForbiddenOverride"),
		!Has("LAND_TAURI_DISABLE_LODGE"),
	));

	if Lane == Profile::Conformance {
		let Numeric_Port = |Name: &str| {
			Environment
				.get(Name)
				.and_then(|Value| Value.parse::<u16>().ok())
				.map(|Value| Value > 0)
				.unwrap_or(false)
		};

		Checks
			.push((String::from("cdpPortConfigured"), Numeric_Port("CdpPort")));

		Checks.push((
			String::from("debugReplEnabled"),
			Environment.get("DebugREPL").map(String::as_str) == Some("1"),
		));

		Checks.push((
			String::from("debugReplPortConfigured"),
			Numeric_Port("DebugREPLPort"),
		));

		Checks.push((
			String::from("portsDistinct"),
			Environment.get("CdpPort") != Environment.get("DebugREPLPort"),
		));
	}

	let Failed: Vec<String> = Checks
		.iter()
		.filter(|(_, Pass)| !*Pass)
		.map(|(Name, _)| Name.clone())
		.collect();

	Gate {
		Pass: Failed.is_empty(),

		Failed,

		Checks,

		Keys,

		Forbidden_Keys_Present: Forbidden_Present,

		Unexpected_Keys: Unexpected,
	}
}

/// Validates the production-parity launch environment.
pub fn Validate(
	Environment: &BBTreeMap<String, String>,

	Extension_Mode: &str,
) -> Gate {
	Validate_For(Profile::ProductionParity, Environment, Extension_Mode)
}

/// Builds the documented platform runtime baseline from the parent process.
pub fn Platform() -> BBTreeMap<String, String> {
	let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

	for Key in PLATFORM_KEYS {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Environment.insert(Key.to_string(), Value);
		}
	}

	Environment
}

/// Composes the complete child environment: platform baseline plus the
/// validated launch map, which wins on any key collision.
pub fn Compose(
	Launch_Environment: &BBTreeMap<String, String>,
) -> BBTreeMap<String, String> {
	let mut Environment = Platform();

	for (Key, Value) in Launch_Environment {
		Environment.insert(Key.clone(), Value.clone());
	}

	Environment
}

// Canonical ScenarioPorts Container kind (`Body = Ports`).
Carrier::Define_Container_Kind!(
	PortsKind,
	"ScenarioPorts",
	Ports,
	Columns = ["CDP", "REPL"]
);

/// Canonical Container row for one Ports.
pub type PortsContainer = Carrier::Row<PortsKind>;

impl Ports {
	/// Wraps this Ports row as one canonical Container row.
	pub fn As_Container(&self) -> PortsContainer {
		PortsContainer::From_Body(
			format!("ScenarioPorts:{}", self.CDP),
			self.clone(),
		)
	}
}

// Canonical ScenarioGate Container kind (`Body = Gate`).
Carrier::Define_Container_Kind!(
	GateKind,
	"ScenarioGate",
	Gate,
	Columns = [
		"Pass",
		"Failed",
		"Checks",
		"Keys",
		"Forbidden_Keys_Present",
		"Unexpected_Keys"
	]
);

/// Canonical Container row for one Gate.
pub type GateContainer = Carrier::Row<GateKind>;

impl Gate {
	/// Wraps this Gate row as one canonical Container row.
	pub fn As_Container(&self) -> GateContainer {
		GateContainer::From_Body(
			format!("ScenarioGate:{}", self.Pass),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
