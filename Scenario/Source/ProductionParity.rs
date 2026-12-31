//! # Scenario::ProductionParity: the migrated production-parity plan
//!
//! ## Contract
//!
//! - `SCHEMA` (`land.production-parity.report/1`) and `LANE`
//!   (`production-parity`): the external report identifiers preserved verbatim.
//! - `Package::Inspect(Directory) -> Value`: the packaged-app evidence the Node
//!   `inspectPackage` produced: resolved directory, app directory,
//!   `Mountain.exe` path and stats, builtin Git presence and the `BUILD.json`
//!   summary.
//! - `Extension::Evidence(Directory) -> Value`: the extension-directory
//!   evidence (`exists`, sorted extension directories, Prettier extension
//!   presence and directory).
//! - `Plan::Build(&Options, &Locate::Environment) -> Result<Value, String>`:
//!   the `mode: "plan"` report with `launchExecuted: false`, the planned run
//!   paths, the launch environment and its validation, the located
//!   extension-host log and `gate.pass: null` (plan only, no gate was
//!   evaluated).
//! - `Environment`: re-exported pure launch-environment build/validate.
//! - `MUST` not launch, stop or modify a product process; the plan is a pure
//!   read of the package, the extension directory and the log pointer.
//!
//! ## Limits
//!
//! - Migrates the plan half of the production-parity lane; the packaged
//!   conformance lifecycle (launch, attach and UI gate) lives in
//!   `Scenario::Adapter::Packaged` and the `conformance-*` definitions.
//! - Per-check `detail` objects are advisory; `pass` and `failed` are the gate
//!   contract.

pub mod Environment;

pub mod Binding;

/// Report schema of the production-parity lane.
pub const SCHEMA: &str = "land.production-parity.report/1";

/// Lane identifier.
pub const LANE: &str = "production-parity";

/// Default CDP port of the lane.
pub const DEFAULT_CDP_PORT: u16 = 9333;

/// Prettier extension identifier.
pub const PRETTIER_EXTENSION_ID: &str = "esbenp.prettier-vscode";

/// Git extension identifier.
pub const GIT_EXTENSION_ID: &str = "vscode.git";

/// Options for one plan report.
#[derive(Clone, Debug)]
pub struct Options {
	/// Packaged app directory to inspect.
	pub Package_Directory: PathBuf,

	/// Extension directory the run would use.
	pub Extension_Source: PathBuf,

	/// `snapshot` or `live`.
	pub Extension_Mode: String,

	/// Root under which `plan-<timestamp>` run directories are planned.
	pub Runs_Directory: PathBuf,

	/// Generated timestamp (UTC RFC 3339 milliseconds).
	pub Generated_At: String,

	/// Log locate options (explicit path or logs directory override).
	pub Log_Options: super::Log::Locate::Options,
}

/// Reads one JSON file, returning `None` when absent or malformed.
fn Read_JSON(Path: &Path) -> Option<Value> {
	let Handle = std::fs::File::open(Path).ok()?;

	serde_json::from_reader::<_, Value>(std::io::BufReader::new(Handle)).ok()
}

/// Reads one optional JSON field, preferring the first present spelling.
fn Pick<'A>(Document: &'A Value, Keys: &[&str]) -> Option<&'A Value> {
	for Key in Keys {
		if let Some(Value) = Document.get(*Key) {
			if !Value.is_null() {
				return Some(Value);
			}
		}
	}

	None
}

/// Turns an optional JSON value into a JSON null when absent.
fn Or_Null(Value: Option<&Value>) -> Value {
	Value.cloned().unwrap_or(Value::Null)
}

/// Formats one epoch-millisecond stamp as UTC RFC 3339 milliseconds.
fn Iso_Millis(Milliseconds: u128) -> String {
	chrono::DateTime::<chrono::Utc>::from_timestamp_millis(
		Milliseconds.min(i64::MAX as u128) as i64,
	)
	.map(|Value| Value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
	.unwrap_or_default()
}

/// Formats a generated timestamp for a run directory name.
pub fn Timestamp_For_File(Generated_At: &str) -> String {
	Generated_At.replace([':', '.'], "-")
}

/// Reads the packaged-app evidence of one directory.
pub fn Inspect_Package(Package_Directory: &Path) -> Value {
	let Resolved = std::path::absolute(Package_Directory)
		.unwrap_or_else(|_| Package_Directory.to_path_buf());

	let App_Directory = Resolved.join("app");

	let Executable_Path = App_Directory.join("Mountain.exe");

	let Build_File = Resolved.join("BUILD.json");

	let Build_Exists = Build_File.exists();

	let Build_Document =
		if Build_Exists { Read_JSON(&Build_File) } else { None };

	let Executable_Exists = Executable_Path.exists();

	let Executable_Stats = if Executable_Exists {
		match std::fs::metadata(&Executable_Path).ok() {
			Some(Metadata) => {
				let Milliseconds = Metadata
					.modified()
					.ok()
					.and_then(|Time| {
						Time.duration_since(std::time::UNIX_EPOCH).ok()
					})
					.map(|Duration| Duration.as_millis())
					.unwrap_or(0);

				serde_json::json!({
					"modifiedAt": Iso_Millis(Milliseconds),
					"size": Metadata.len(),
				})
			},

			None => Value::Null,
		}
	} else {
		Value::Null
	};

	let Executable_SHA256 = if Executable_Exists {
		Hosted::Digest::Stream::Read(&Executable_Path)
			.ok()
			.map(|(Digest, _)| Digest)
	} else {
		None
	};

	let Builtin_Git_Candidates = [
		App_Directory
			.join("Static")
			.join("extensions")
			.join("git")
			.join("package.json"),
		App_Directory
			.join("Static")
			.join("Application")
			.join("extensions")
			.join("git")
			.join("package.json"),
		App_Directory
			.join("Resources")
			.join("extensions")
			.join("git")
			.join("package.json"),
	];

	let Builtin_Git_Present =
		Builtin_Git_Candidates.iter().any(|Candidate| Candidate.exists());

	let Build = if Build_Exists {
		let Keys: Vec<String> = Build_Document
			.as_ref()
			.and_then(Value::as_object)
			.map(|Object| Object.keys().take(40).cloned().collect())
			.unwrap_or_default();

		let Document = Build_Document.as_ref();

		serde_json::json!({
			"buildKind": Document.and_then(|Value| Pick(Value, &["buildKind"])).cloned().unwrap_or(Value::Null),
			"builtAt": Document.and_then(|Value| Pick(Value, &["builtAt", "generatedAt"])).cloned().unwrap_or(Value::Null),
			"declaredExecutableSHA256": Document.and_then(|Value| Pick(Value, &["exeSha256"])).cloned().unwrap_or(Value::Null),
			"features": Document.and_then(|Value| Pick(Value, &["features", "cargoFeatures"])).cloned().unwrap_or(Value::Null),
			"keys": Keys,
			"path": Build_File.display().to_string(),
			"profile": Document.and_then(|Value| Pick(Value, &["profile", "Profile"])).cloned().unwrap_or(Value::Null),
		})
	} else {
		serde_json::json!({
			"error": Value::Null,
			"exists": false,
			"path": Build_File.display().to_string(),
		})
	};

	let Declared_SHA256 = Build_Document
		.as_ref()
		.and_then(|Document| Pick(Document, &["exeSha256", "executableSHA256"]))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Declared_SHA256_Matches = if Declared_SHA256.is_empty() {
		Value::Null
	} else {
		Value::Bool(
			Executable_SHA256
				.as_deref()
				.map(|Actual| Actual.eq_ignore_ascii_case(&Declared_SHA256))
				.unwrap_or(false),
		)
	};

	serde_json::json!({
		"appDirectory": App_Directory.display().to_string(),
		"build": Build,
		"builtinGitPresent": Builtin_Git_Present,
		"declaredSHA256Matches": Declared_SHA256_Matches,
		"directory": Resolved.display().to_string(),
		"executableExists": Executable_Exists,
		"executablePath": Executable_Path.display().to_string(),
		"executableSHA256": Executable_SHA256,
		"executableStats": Executable_Stats,
	})
}

/// Reads the extension-directory evidence of one directory.
pub fn Read_Extension_Directory(Extensions_Directory: &Path) -> Value {
	let Directory = Extensions_Directory.display().to_string();

	let Exists = Extensions_Directory.exists();

	let mut Extension_Directories: Vec<String> = Vec::new();

	let mut Candidates: Vec<Value> = Vec::new();

	let mut Valid: Vec<(String, String, String)> = Vec::new();

	if Exists {
		if let Ok(Entries) = std::fs::read_dir(Extensions_Directory) {
			for Entry in Entries.flatten() {
				if !Entry.file_type().map(|Kind| Kind.is_dir()).unwrap_or(false)
				{
					continue;
				}

				let Name = Entry.file_name().to_string_lossy().into_owned();

				Extension_Directories.push(Name.clone());

				let Lower_Name = Name.to_ascii_lowercase();

				let Prefix = PRETTIER_EXTENSION_ID.to_ascii_lowercase();

				if Lower_Name == Prefix
					|| Lower_Name.starts_with(&format!("{Prefix}-"))
				{
					let Package_Path = Entry.path().join("package.json");

					let mut Valid_Manifest = false;

					let mut Version_Text = String::new();

					let mut Manifest_Name = String::new();

					let mut Manifest_Publisher = String::new();

					let mut Candidate_Error: Option<String> = None;

					match std::fs::File::open(&Package_Path).ok().and_then(
						|Handle| {
							serde_json::from_reader::<_, Value>(
								std::io::BufReader::new(Handle),
							)
							.ok()
						},
					) {
						Some(Document) => {
							Manifest_Name = Document
								.get("name")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							Manifest_Publisher = Document
								.get("publisher")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							Version_Text = Document
								.get("version")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							Valid_Manifest = Manifest_Publisher == "esbenp"
								&& Manifest_Name == "prettier-vscode"
								&& !Version_Text.is_empty();

							if !Valid_Manifest {
								Candidate_Error = Some(String::from(
									"manifest is not esbenp.prettier-vscode",
								));
							}
						},

						None => {
							Candidate_Error =
								Some(String::from("package.json unreadable"));
						},
					}

					Candidates.push(serde_json::json!({
						"directoryName": Name,
						"error": Candidate_Error,
						"manifestName": Manifest_Name,
						"manifestPublisher": Manifest_Publisher,
						"valid": Valid_Manifest,
						"version": if Version_Text.is_empty() { Value::Null } else { Value::String(Version_Text.clone()) },
					}));

					if Valid_Manifest {
						Valid.push((
							Entry.path().display().to_string(),
							Name.clone(),
							Version_Text,
						));
					}
				}
			}
		}
	}

	Extension_Directories.sort();

	Valid.sort_by(|Left, Right| {
		Version_Order(&Right.2, &Left.2).then_with(|| Left.1.cmp(&Right.1))
	});

	let Selected = Valid.first().cloned();

	let Prettier_Present = !Valid.is_empty();

	serde_json::json!({
		"directory": Directory,
		"exists": Exists,
		"extensionDirectories": Extension_Directories,
		"prettierCandidates": Candidates,
		"prettierExtensionDirectory": Selected.as_ref().map(|Entry| Entry.0.clone()),
		"prettierExtensionPresent": Prettier_Present,
		"prettierExtensionValid": Prettier_Present,
		"prettierExtensionVersion": Selected.as_ref().map(|Entry| Entry.2.clone()),
		"prettierMultipleValid": Valid.len() > 1,
	})
}

/// Compares two dotted version strings numerically.
fn Version_Order(Left: &str, Right: &str) -> std::cmp::Ordering {
	let Parts = |Text: &str| -> Vec<u32> {
		Text.split(|Character| {
			Character == '.' || Character == '-' || Character == '+'
		})
		.map(|Part| {
			Part.chars()
				.take_while(|Character| Character.is_ascii_digit())
				.collect::<String>()
				.parse::<u32>()
				.unwrap_or(0)
		})
		.collect()
	};

	let Left_Parts = Parts(Left);

	let Right_Parts = Parts(Right);

	for Index in 0..Left_Parts.len().max(Right_Parts.len()) {
		let Left_Value = Left_Parts.get(Index).copied().unwrap_or(0);

		let Right_Value = Right_Parts.get(Index).copied().unwrap_or(0);

		match Left_Value.cmp(&Right_Value) {
			std::cmp::Ordering::Equal => continue,

			Other => return Other,
		}
	}

	Left.cmp(Right)
}

/// The limitations list recorded in every plan report.
pub fn Limitations() -> Vec<String> {
	vec![
		String::from(
			"Requires a secondary monitor for the canonical no-focus launcher; the launcher refuses to activate/focus the app on the primary display.",
		),
		String::from(
			"Launch mode opens the real packaged app against the real default user-data profile (%APPDATA%/%LOCALAPPDATA% fiddee.editor.binary); it appends exthost.log and may update recent-workspace/window state. Extension mode snapshot copies ~/.fiddee/extensions into the run directory and passes Lodge=<snapshot> so the real user extension directory is not modified.",
		),
		String::from(
			"CDP attachment uses the debug build's CdpPort env (an automation-only port); it does not set Smoke=1, USER_DATA_PATH, LAND_TAURI_DISABLE_LODGE or DebugREPL.",
		),
		String::from(
			"Attach mode is diagnostic: it cannot guarantee the exthost.log tail belongs to the inspected process and does not supply the fresh workspace expected-file assertions unless --workspace/--expected-changed-file are given.",
		),
		String::from(
			"Prettier verification in the conformance scenarios covers activation, canonical status-bar identity (id suffix, text, aria, codicon, exactly once) and format-once; the parity plan itself launches nothing.",
		),
		String::from(
			"Global [id] uniqueness is gated on the final .monaco-workbench snapshot plus statusbar/part observer records; the observer starts after CDP attach and cannot see duplicates that existed and vanished before attach.",
		),
		String::from(
			"Statusbar duplicate aria-label/title/text and Prettier contract are hard gates in conformance-statusbar-prettier through the typed Conformance invariants; the parity plan records raw evidence only.",
		),
		String::from(
			"Package binding (executable SHA-256, declared BUILD.json hash, process id and effective extension root) is evaluated by ProductionParity::Binding and the package-binding invariant; plan and attach-only reports carry launchExecuted=false and cannot satisfy requireLaunch, while conformance-package-binding supplies launch evidence through Adapter::Packaged::Launch.",
		),
		String::from(
			"No product build or source change is performed by this lane.",
		),
	]
}

/// Builds the validation JSON block from the pure gate.
pub fn Validation_JSON(
	Gate: &Environment::Gate,

	Launch_Environment: &BBTreeMap<String, String>,

	Extension_Mode: &str,
) -> Value {
	let mut Checks = serde_json::Map::new();

	for (Name, Pass) in &Gate.Checks {
		let Detail = match Name.as_str() {
			"noForbiddenKeys" | "noDebugREPLOrTestOverrides" => {
				serde_json::json!({
					"present": Gate.Forbidden_Keys_Present,
				})
			},

			"noUnexpectedKeys" => {
				serde_json::json!({
					"unexpected": Gate.Unexpected_Keys,
				})
			},

			"workspaceOpenPresent" => {
				serde_json::json!({
					"value": Launch_Environment.get("Open"),
				})
			},

			"lodgeOnlyForSnapshot" | "lodgeIsNotForbiddenOverride" => {
				serde_json::json!({
					"extensionMode": Extension_Mode,
					"lodge": Launch_Environment.get("Lodge"),
				})
			},

			_ => {
				serde_json::json!({
					"present": Gate.Forbidden_Keys_Present,
				})
			},
		};

		Checks.insert(
			Name.clone(),
			serde_json::json!({
				"detail": Detail,
				"pass": Pass,
			}),
		);
	}

	serde_json::json!({
		"checks": Value::Object(Checks),
		"environment": Launch_Environment,
		"failed": Gate.Failed,
		"forbiddenKeysPresent": Gate.Forbidden_Keys_Present,
		"keys": Gate.Keys,
		"pass": Gate.Pass,
	})
}

/// Builds the complete `land.production-parity.report/1` plan report.
pub fn Build_Plan(
	Options: &Options,

	Log_Environment: &super::Log::Locate::Environment,
) -> Result<Value, String> {
	let Generated_At = Options.Generated_At.clone();

	let Run_Directory = Options
		.Runs_Directory
		.join(format!("plan-{}", Timestamp_For_File(&Generated_At)));

	let Workspace_Path = Run_Directory.join("workspace");

	let Snapshot = Options.Extension_Mode == "snapshot";

	let Effective_Extension_Root = if Snapshot {
		Run_Directory.join("profile-snapshot").join("extensions")
	} else {
		Options.Extension_Source.clone()
	};

	let Workspace_Text = Workspace_Path.display().to_string();

	let Extension_Text = Effective_Extension_Root.display().to_string();

	let Launch_Environment = Environment::Build(
		&Workspace_Text,
		if Snapshot { Some(Extension_Text.as_str()) } else { None },
		&Options.Extension_Mode,
	)?;

	let Gate =
		Environment::Validate(&Launch_Environment, &Options.Extension_Mode);

	let Package_Info = Inspect_Package(&Options.Package_Directory);

	let Extension_Evidence =
		Read_Extension_Directory(&Options.Extension_Source);

	let Binding_Gate = Binding::Evaluate(
		&Package_Info,
		&Extension_Evidence,
		&Binding::Request {
			Expected_SHA256: None,

			Expected_PID: None,

			Expected_Extension_Root: None,

			Require_Prettier: false,

			Require_Launch: false,

			Process_ID: None,
		},
	);

	let Located = super::Log::Locate::Fn(&Options.Log_Options, Log_Environment);

	let Extension_Host_Log = match &Located.Selected {
		Some(Entry) => {
			serde_json::to_value(Entry)
				.map_err(|Cause| format!("log entry JSON: {Cause}"))?
		},

		None => {
			serde_json::json!({
				"exists": false,
				"path": Located.Candidates.first(),
			})
		},
	};

	let Active_File = Workspace_Path.join("src").join("app.js");

	let Validation =
		Validation_JSON(&Gate, &Launch_Environment, &Options.Extension_Mode);

	Ok(serde_json::json!({
		"extensionHostLog": Extension_Host_Log,
		"extensionSource": Extension_Evidence,
		"gate": {
			"note": "Plan only: no Mountain.exe was launched, no user state was touched, and no gate was evaluated. Run --launch for a real gate report.",
			"pass": Value::Null,
		},
		"generatedAt": Generated_At,
		"lane": LANE,
		"launchEnvironment": Launch_Environment,
		"launchEnvironmentValidation": Validation,
		"launchExecuted": false,
		"limitations": Limitations(),
		"mode": "plan",
		"package": Package_Info,
		"packageBinding": Binding_Gate.Value,
		"plannedRun": {
			"activeFilePath": Active_File.display().to_string(),
			"effectiveExtensionRoot": Extension_Text,
			"expectedChangedFiles": ["app.js", "untracked-note.txt"],
			"extensionMode": Options.Extension_Mode,
			"extensionSnapshotRequired": Snapshot,
			"modifiedFile": "src/app.js",
			"runDirectory": Run_Directory.display().to_string(),
			"untrackedFile": "notes/untracked-note.txt",
			"workspacePath": Workspace_Text,
		},
		"schema": SCHEMA,
	}))
}

#[cfg(test)]
mod Tests {
	use super::Read_JSON;

	#[test]
	fn reads_large_json_and_rejects_malformed() {
		let Root =
			TestSupport::Scratch::Dir::Fn("land-scenario-parity-json", "root");

		let At = Root.join("large.json");

		let Padding = "x".repeat(200_000);

		std::fs::write(&At, format!("{{\"pad\":\"{Padding}\",\"value\":7}}"))
			.expect("write json");

		let Value = Read_JSON(&At).expect("read large json");

		assert_eq!(
			Value.get("value").and_then(serde_json::Value::as_u64),
			Some(7)
		);

		assert!(Read_JSON(&Root.join("missing.json")).is_none());

		let Bad = Root.join("bad.json");

		std::fs::write(&Bad, b"{not json").expect("write bad");

		assert!(Read_JSON(&Bad).is_none());

		let Invalid = Root.join("invalid.json");

		std::fs::write(&Invalid, [0xFFu8]).expect("write invalid");

		assert!(Read_JSON(&Invalid).is_none());

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

/// Validates one Options row: Extension_Mode is required.
pub fn Validate_Options(Body: &Options) -> Result<(), String> {
	if Body.Extension_Mode.trim().is_empty() {
		return Err(String::from(
			"ScenarioOptions: Extension_Mode is required",
		));
	}

	Ok(())
}

/// Canonical ScenarioOptions Container kind (`Body = Options`).
Carrier::Define_Container_Kind!(
	OptionsKind,
	"ScenarioOptions",
	Options,
	Columns = [
		"Package_Directory",
		"Extension_Source",
		"Extension_Mode",
		"Runs_Directory",
		"Generated_At",
		"Log_Options"
	],
	Validate = Validate_Options
);
/// Canonical Container row for one Options.
pub type OptionsContainer = Carrier::Row<OptionsKind>;

impl Options {
	/// Wraps this Options row as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("ScenarioOptions:{}", self.Extension_Mode),
			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
