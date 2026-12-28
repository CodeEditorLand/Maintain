//! # Test::Scenario::ProductionParity::Environment: the launch environment contract
//!
//! ## Contract
//!
//! - `Build(Workspace_Path, Extension_Root, Extension_Mode) -> Result<Map,
//!   String>`: builds the ONLY environment the production-parity lane forwards
//!   to the app: `Open` always, and `Lodge` only in `snapshot` extension mode.
//! - `Validate(Map, Extension_Mode) -> Gate`: checks the map against the
//!   forbidden synthetic/isolation keys and the allowed key set, returning
//!   `Pass`, the failed check names in check order and each check's boolean.
//! - `FORBIDDEN` and `ALLOWED`: the closed key vocabulary; the validator reads
//!   these tables and nothing else.
//! - `MUST` stay dependency-free (`std` only) so the contract can be tested
//!   against the Node `validateLaunchEnvironment` selftest from an extracted
//!   harness.
//!
//! ## Limits
//!
//! - Pure data validation; it launches nothing and touches no file.

/// Environment keys that would make a run synthetic or isolated.
pub const FORBIDDEN:[&str; 15] = [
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
pub const ALLOWED:[&str; 2] = ["Open", "Lodge"];

/// One validation outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {

	/// Whether every check passed.
	pub Pass:bool,

	/// Failed check names in check order.
	pub Failed:Vec<String>,

	/// Every check name with its boolean outcome, in check order.
	pub Checks:Vec<(String, bool)>,

	/// Environment keys present, in sorted order.
	pub Keys:Vec<String>,

	/// Forbidden keys present.
	pub Forbidden_Keys_Present:Vec<String>,

	/// Keys outside the allowed set.
	pub Unexpected_Keys:Vec<String>,
}

/// Builds the launch environment for one run.
pub fn Build(
	Workspace_Path:&str,

	Extension_Root:Option<&str>,

	Extension_Mode:&str,
) -> Result<BTreeMap<String, String>, String> {

	if Workspace_Path.is_empty() {
		return Err(String::from("workspacePath is required"));
	}

	if !matches!(Extension_Mode, "snapshot" | "live") {
		return Err(format!("unsupported extensionMode: {Extension_Mode}"));
	}

	let mut Environment:BTreeMap<String, String> = BTreeMap::new();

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

	Ok(Environment)
}

/// Validates one launch environment against the closed key vocabulary.
pub fn Validate(
	Environment:&BTreeMap<String, String>,

	Extension_Mode:&str,
) -> Gate {

	let Keys:Vec<String> = Environment.keys().cloned().collect();

	let Forbidden_Present:Vec<String> = Keys
		.iter()
		.filter(|Key| FORBIDDEN.contains(&Key.as_str()))
		.cloned()
		.collect();

	let Unexpected:Vec<String> = Keys
		.iter()
		.filter(|Key| !ALLOWED.contains(&Key.as_str()))
		.cloned()
		.collect();

	let Has = |Name:&str| Keys.iter().any(|Key| Key == Name);

	let Non_Empty = |Name:&str| {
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

	let Override_Present:Vec<String> = Forbidden_Present
		.iter()
		.filter(|Key| !Override_Keys.contains(&Key.as_str()))
		.cloned()
		.collect();

	let mut Checks:Vec<(String, bool)> = Vec::new();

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

	let Failed:Vec<String> = Checks
		.iter()
		.filter(|(_, Pass)| !*Pass)
		.map(|(Name, _)| Name.clone())
		.collect();

	Gate {
		Pass:Failed.is_empty(),

		Failed,

		Checks,

		Keys,

		Forbidden_Keys_Present:Forbidden_Present,

		Unexpected_Keys:Unexpected,
	}
}

use std::collections::BTreeMap;
