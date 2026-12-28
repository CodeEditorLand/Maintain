//! # Test::Scenario::Log::Locate: locate the current extension-host log
//!
//! ## Contract
//!
//! - `Locate::Fn(&Options, &Environment) -> Located`: discovers the current
//!   extension-host log in the documented pointer-first order: an explicit
//!   path, then `<logs>/exthost-run.json` -> `LogPath`, then the newest
//!   `runs/<id>/run.json` -> `LogPath`, then the legacy `<logs>/exthost.log`.
//! - `Cocoon_Locate`: finds the newest `CocoonInitData.json` candidate and
//!   reads its `logsLocation` value, which contributes one more logs directory.
//! - `Environment`: the process environment the locator reads (`APPDATA`,
//!   `LOCALAPPDATA`, `TEMP`, the user profile and `LAND_LOGS_DIRECTORY`); the
//!   caller builds it once so the locator is deterministic in tests.
//! - `Pointer`: the parsed `exthost-run.json` / `runs/<id>/run.json` record
//!   with its `LogPath` resolved relative to the pointer file.
//! - `MUST` select the newest entry per source and prefer explicit, then
//!   pointer, then run-directory, then legacy.
//!
//! ## Limits
//!
//! - Reads pointer JSON through `serde_json`; malformed pointer or run records
//!   are skipped so the later fallbacks still run.
//! - Timestamps are UTC RFC 3339 milliseconds.

/// Input paths for one locate call.
#[derive(Clone, Debug, Default)]
pub struct Options {

	/// Explicit `--Exthost-Log` override.
	pub Explicit_Path:Option<PathBuf>,

	/// Explicit logs directory override.
	pub Logs_Directory:Option<PathBuf>,
}

/// Process environment values the locator reads.
#[derive(Clone, Debug, Default)]
pub struct Environment {

	/// `APPDATA` value.
	pub App_Data:Option<String>,

	/// `LOCALAPPDATA` value.
	pub Local_App_Data:Option<String>,

	/// `TEMP` value.
	pub Temporary:Option<String>,

	/// User profile or home directory.
	pub User_Profile:Option<String>,

	/// `LAND_LOGS_DIRECTORY` value.
	pub Land_Logs_Directory:Option<String>,
}

impl Environment {

	/// Reads the locator environment from the current process.
	pub fn Current() -> Self {
		let Read = |Name:&str| std::env::var(Name).ok();

		Self {
			App_Data:Read("APPDATA"),

			Local_App_Data:Read("LOCALAPPDATA"),

			Temporary:Read("TEMP").or_else(|| Read("TMP")),

			User_Profile:Read("USERPROFILE").or_else(|| Read("HOME")),

			Land_Logs_Directory:Read("LAND_LOGS_DIR"),
		}
	}
}

/// One existing `CocoonInitData.json` candidate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cocoon_Candidate {

	/// Candidate path.
	#[serde(rename = "path")]
	pub Path:String,

	/// File size in bytes.
	#[serde(rename = "size")]
	pub Size:u64,

	/// Modification time in epoch milliseconds.
	#[serde(rename = "modifiedMilliseconds")]
	pub Modified_Milliseconds:u128,

	/// Modification time as UTC RFC 3339 milliseconds.
	#[serde(rename = "modifiedAt")]
	pub Modified_At:String,
}

/// Result of the Cocoon init-data search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cocoon_Init {

	/// Every candidate path examined, in order.
	#[serde(rename = "candidates")]
	pub Candidates:Vec<String>,

	/// Existing candidates, newest first.
	#[serde(rename = "existing")]
	pub Existing:Vec<Cocoon_Candidate>,

	/// Selected candidate.
	#[serde(rename = "selected")]
	pub Selected:Option<Cocoon_Candidate>,
}

/// Parsed run pointer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pointer {

	/// Base logs directory recorded by the pointer.
	#[serde(rename = "baseLogsDirectory")]
	pub Base_Logs_Directory:Option<Value>,

	/// Run directory recorded by the pointer.
	#[serde(rename = "directory")]
	pub Directory:Option<Value>,

	/// Header recorded by the pointer.
	#[serde(rename = "header")]
	pub Header:Option<Value>,

	/// Local timestamp recorded by the pointer.
	#[serde(rename = "localTimestamp")]
	pub Local_Timestamp:Option<Value>,

	/// Resolved log path.
	#[serde(rename = "logPath")]
	pub Log_Path:String,

	/// Metadata path recorded by the pointer.
	#[serde(rename = "metadataPath")]
	pub Metadata_Path:Option<Value>,

	/// Parent process identifier.
	#[serde(rename = "parentProcessID")]
	pub Parent_Process_ID:Option<Value>,

	/// Pointer file path.
	#[serde(rename = "pointerPath")]
	pub Pointer_Path:String,

	/// Process identifier.
	#[serde(rename = "processID")]
	pub Process_ID:Option<Value>,

	/// Run identifier.
	#[serde(rename = "runID")]
	pub Run_ID:Option<Value>,

	/// Pointer schema.
	#[serde(rename = "schema")]
	pub Schema:Option<Value>,

	/// Run start timestamp.
	#[serde(rename = "startedAt")]
	pub Started_At:Option<Value>,
}

/// Serialized `[land-run]` header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Header_Value {

	/// First log line.
	#[serde(rename = "firstLine")]
	pub First_Line:String,

	/// Parent process identifier.
	#[serde(rename = "parentPID")]
	pub Parent_PID:u32,

	/// Extension-host process identifier.
	#[serde(rename = "pid")]
	pub PID:u32,

	/// Run identifier.
	#[serde(rename = "runID")]
	pub Run_ID:String,

	/// Optional start timestamp token.
	#[serde(rename = "startedAt")]
	pub Started_At:Option<String>,
}

impl From<super::Header::Header> for Header_Value {

	fn from(Value:super::Header::Header) -> Self {
		Self {
			First_Line:Value.First_Line,

			Parent_PID:Value.Parent_PID,

			PID:Value.PID,

			Run_ID:Value.Run_ID,

			Started_At:Value.Started_At,
		}
	}
}

/// One existing log candidate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Log_Entry {

	/// Modification time as UTC RFC 3339 milliseconds.
	#[serde(rename = "modifiedAt")]
	pub Modified_At:String,

	/// Modification time in epoch milliseconds.
	#[serde(rename = "modifiedMilliseconds")]
	pub Modified_Milliseconds:u128,

	/// Log path.
	#[serde(rename = "path")]
	pub Path:String,

	/// Parsed `[land-run]` header.
	#[serde(rename = "runMetadata")]
	pub Run_Metadata:Option<Header_Value>,

	/// Whether the log is run-scoped.
	#[serde(rename = "runScoped")]
	pub Run_Scoped:bool,

	/// File size in bytes.
	#[serde(rename = "size")]
	pub Size:u64,

	/// Discovery source: `explicit`, `pointer`, `run-directory` or `legacy`.
	#[serde(rename = "source")]
	pub Source:String,

	/// Pointer that selected this entry, when any.
	#[serde(rename = "pointer", skip_serializing_if = "Option::is_none")]
	pub Pointer:Option<Pointer>,
}

/// Result of one locate call.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Located {

	/// Every candidate path examined, in order.
	#[serde(rename = "candidates")]
	pub Candidates:Vec<String>,

	/// Existing entries, in discovery order.
	#[serde(rename = "existing")]
	pub Existing:Vec<Log_Entry>,

	/// Logs directories examined, in order.
	#[serde(rename = "logsDirectories")]
	pub Logs_Directories:Vec<String>,

	/// Pointer that selected the entry, when any.
	#[serde(rename = "pointer")]
	pub Pointer:Option<Pointer>,

	/// Whether the selected entry is run-scoped.
	#[serde(rename = "runScoped")]
	pub Run_Scoped:bool,

	/// Selected entry.
	#[serde(rename = "selected")]
	pub Selected:Option<Log_Entry>,

	/// Source of the selected entry.
	#[serde(rename = "source")]
	pub Source:Option<String>,
}

/// Application data folders that hold `CocoonInitData.json` or `logs`.
pub const DATA_FOLDERS:[&str; 6] =
	["fiddee.editor.binary", "fiddee", "FIDDEE", ".fiddee", "land", "Code"];

/// Adds a non-empty value once, preserving order.
fn Add_Unique(List:&mut Vec<String>, Value:Option<String>) {

	if let Some(Value) = Value {
		if !Value.is_empty() && !List.contains(&Value) {
			List.push(Value);
		}
	}
}

/// Normalizes a directory to an absolute path spelling.
fn Resolve(Directory:&str) -> String {

	std::path::absolute(Path::new(Directory))
		.map(|Path| Path.display().to_string())
		.unwrap_or_else(|_| Directory.to_string())
}

/// Formats epoch milliseconds as UTC RFC 3339 milliseconds.
fn Iso_Millis(Milliseconds:u128) -> String {

	chrono::DateTime::<chrono::Utc>::from_timestamp_millis(
		Milliseconds.min(i64::MAX as u128) as i64,
	)
	.map(|Value| Value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
	.unwrap_or_default()
}

/// Reads modification time and size of one file.
fn File_Stamp(Path:&Path) -> Option<(u64, u128, String)> {

	let Metadata = std::fs::metadata(Path).ok()?;

	if !Metadata.is_file() {
		return None;
	}

	let Milliseconds = Metadata
		.modified()
		.ok()
		.and_then(|Time| Time.duration_since(std::time::UNIX_EPOCH).ok())
		.map(|Duration| Duration.as_millis())
		.unwrap_or(0);

	Some((Metadata.len(), Milliseconds, Iso_Millis(Milliseconds)))
}

/// Finds existing `CocoonInitData.json` candidates, newest first.
pub fn Cocoon_Locate(
	Explicit_Path:Option<&Path>,

	Environment:&Environment,
) -> Cocoon_Init {

	let mut Candidates:Vec<String> = Vec::new();

	Add_Unique(
		&mut Candidates,

		Explicit_Path.map(|Path| Path.display().to_string()),
	);

	for Base in
		[Environment.App_Data.as_deref(), Environment.Local_App_Data.as_deref()]
			.into_iter()
			.flatten()

	{
		for Folder in DATA_FOLDERS {
			Add_Unique(
				&mut Candidates,

				Some(
					Path::new(Base)
						.join(Folder)
						.join("CocoonInitData.json")
						.display()
						.to_string(),
				),
			);
		}
	}

	let mut Existing:Vec<Cocoon_Candidate> = Vec::new();

	for Candidate in &Candidates {
		if let Some((Size, Milliseconds, Modified_At)) =
			File_Stamp(Path::new(Candidate))

		{
			Existing.push(Cocoon_Candidate {
				Path:Candidate.clone(),

				Size,

				Modified_Milliseconds:Milliseconds,

				Modified_At,
			});
		}
	}

	Existing.sort_by(|Left, Right| {
		Right.Modified_Milliseconds.cmp(&Left.Modified_Milliseconds)
	});

	let Selected = Existing.first().cloned();

	Cocoon_Init { Candidates, Existing, Selected }
}

/// Whether a path has the `runs/<id>/exthost.log` run-scoped shape.
pub fn Is_Run_Scoped_Path(Path:&str) -> bool {

	let Lower = Path.to_ascii_lowercase();

	let Parts:Vec<&str> =
		Lower.split(['\\', '/']).filter(|Part| !Part.is_empty()).collect();

	let Length = Parts.len();

	Length >= 3
		&& Parts[Length - 1] == "exthost.log"
		&& Parts[Length - 3] == "runs"
		&& !Parts[Length - 2].is_empty()
}

/// Finds the first `logsLocation` string value in a JSON document.
fn Find_Logs_Location(Value:&Value, Depth:usize) -> Option<String> {

	if Depth > 4 {
		return None;
	}

	let Object = Value.as_object()?;

	for (Key, Nested) in Object {
		if Key.eq_ignore_ascii_case("logsLocation") {
			if let Some(Text) = Nested.as_str() {
				let Trimmed = Text.trim();

				if !Trimmed.is_empty() {
					return Some(Trimmed.to_string());
				}
			}
		}

		if let Some(Found) = Find_Logs_Location(Nested, Depth + 1) {
			return Some(Found);
		}
	}

	None
}

/// Resolves the pointer record from one JSON document.
fn Pointer_From_JSON(
	JSON:&Value,

	Pointer_Path:&Path,

	Fallback_Directory:Option<&Path>,
) -> Option<Pointer> {

	let Pick = |Keys:&[&str]| -> Option<Value> {
		for Key in Keys {
			if let Some(Value) = JSON.get(*Key) {
				if !Value.is_null() {
					return Some(Value.clone());
				}
			}
		}

		None
	};

	let Raw_Log_Path = Pick(&["LogPath", "logPath", "log_path"])
		.and_then(|Value| Value.as_str().map(str::to_string))
		.filter(|Value| !Value.is_empty())
		.or_else(|| {
			Fallback_Directory.map(|Directory| {
				Directory.join("exthost.log").display().to_string()
			})
		})?;

	let Log_Path = if Path::new(&Raw_Log_Path).is_absolute() {
		Raw_Log_Path
	} else {
		Pointer_Path
			.parent()
			.map(|Directory| Directory.join(&Raw_Log_Path))
			.unwrap_or_else(|| PathBuf::from(&Raw_Log_Path))
			.display()
			.to_string()
	};

	Some(Pointer {
		Base_Logs_Directory:Pick(&["BaseLogsDirectory"]),

		Directory:Pick(&["Directory"]),

		Header:Pick(&["Header"]),

		Local_Timestamp:Pick(&["LocalTimestamp"]),

		Log_Path,

		Metadata_Path:Pick(&["MetadataPath"]),

		Parent_Process_ID:Pick(&["ParentProcessID", "parentPID"]),

		Pointer_Path:Pointer_Path.display().to_string(),

		Process_ID:Pick(&["ProcessID", "pid"]),

		Run_ID:Pick(&["RunID", "runId"]),

		Schema:Pick(&["Schema", "schema"]),

		Started_At:Pick(&["StartedAt", "startedAt"]),
	})
}

/// Whether the pointer schema is absent or the supported `land.exthost-run/1`.
fn Schema_Accepted(JSON:&Value) -> bool {

	let Value = JSON.get("Schema").or_else(|| JSON.get("schema"));

	match Value {
		None | Some(Value::Null) => true,

		Some(Value::String(Text)) => Text == "land.exthost-run/1",

		Some(_) => false,
	}
}

/// Builds one existing log entry.
fn Make_Entry(
	FilePath:&str,

	Source:&str,

	Run_Scoped_Extra:bool,

	Pointer:Option<Pointer>,
) -> Option<Log_Entry> {

	let (Size, Milliseconds, Modified_At) = File_Stamp(Path::new(FilePath))?;

	let Header = super::Header::Parse_File(Path::new(FilePath));

	let Run_Scoped =
		Header.is_some() || Run_Scoped_Extra || Is_Run_Scoped_Path(FilePath);

	Some(Log_Entry {
		Modified_At,

		Modified_Milliseconds:Milliseconds,

		Path:FilePath.to_string(),

		Run_Metadata:Header.map(Header_Value::from),

		Run_Scoped,

		Size,

		Source:Source.to_string(),

		Pointer,
	})
}

/// Locates the current extension-host log.
pub fn Fn(Options:&Options, Environment:&Environment) -> Located {

	let mut Candidates:Vec<String> = Vec::new();

	let mut Existing:Vec<Log_Entry> = Vec::new();

	let mut Logs_Directories:Vec<String> = Vec::new();

	let Add_Logs_Dir = |List:&mut Vec<String>, Directory:Option<String>| {
		if let Some(Directory) = Directory {
			if !Directory.is_empty() {
				let Resolved = Resolve(&Directory);

				if !List.contains(&Resolved) {
					List.push(Resolved);
				}
			}
		}
	};

	Add_Logs_Dir(
		&mut Logs_Directories,

		Options.Logs_Directory.as_ref().map(|Path| Path.display().to_string()),
	);

	Add_Logs_Dir(
		&mut Logs_Directories,

		Environment.Land_Logs_Directory.clone(),
	);

	let Init = Cocoon_Locate(None, Environment);

	if let Some(Selected) = &Init.Selected {
		if let Ok(Text) = std::fs::read_to_string(&Selected.Path) {
			if let Ok(JSON) = serde_json::from_str::<Value>(&Text) {
				if let Some(Location) = Find_Logs_Location(&JSON, 0) {
					Add_Logs_Dir(&mut Logs_Directories, Some(Location));
				}
			}
		}
	}

	for Base in
		[Environment.Local_App_Data.as_deref(), Environment.App_Data.as_deref()]
			.into_iter()
			.flatten()

	{
		for Folder in DATA_FOLDERS {
			Add_Logs_Dir(
				&mut Logs_Directories,

				Some(
					Path::new(Base)
						.join(Folder)
						.join("logs")
						.display()
						.to_string(),
				),
			);
		}
	}

	let Temporary = Environment
		.Temporary
		.clone()
		.unwrap_or_else(|| std::env::temp_dir().display().to_string());

	Add_Logs_Dir(
		&mut Logs_Directories,

		Some(
			Path::new(&Temporary)
				.join("land-exthost-logs")
				.display()
				.to_string(),
		),
	);

	if let Some(Local) = &Environment.Local_App_Data {
		Add_Logs_Dir(
			&mut Logs_Directories,

			Some(
				Path::new(Local)
					.join("Temp")
					.join("land-exthost-logs")
					.display()
					.to_string(),
			),
		);
	}

	if let Some(Home) = &Environment.User_Profile {
		Add_Logs_Dir(
			&mut Logs_Directories,

			Some(
				Path::new(Home)
					.join(".fiddee")
					.join("logs")
					.display()
					.to_string(),
			),
		);
	}

	let mut Seen_Paths:BTreeSet<String> = BTreeSet::new();

	let Push_Entry = |Existing:&mut Vec<Log_Entry>,

	                  Seen_Paths:&mut BTreeSet<String>,

	                  Entry:Option<Log_Entry>| {
		if let Some(Entry) = Entry {
			let Key = Resolve(&Entry.Path).to_ascii_lowercase();

			if Seen_Paths.insert(Key) {
				Existing.push(Entry);
			}
		}
	};

	if let Some(Explicit) = &Options.Explicit_Path {
		let mut Explicit_File = Explicit.display().to_string();

		if Explicit.exists() && Explicit.is_dir() {
			Explicit_File = Explicit.join("exthost.log").display().to_string();

			Add_Logs_Dir(
				&mut Logs_Directories,

				Some(Explicit.display().to_string()),
			);
		}

		Add_Unique(&mut Candidates, Some(Explicit_File.clone()));

		Push_Entry(
			&mut Existing,

			&mut Seen_Paths,

			Make_Entry(&Explicit_File, "explicit", false, None),
		);
	}

	for Logs_Dir in &Logs_Directories {
		let Pointer_Path = Path::new(Logs_Dir).join("exthost-run.json");

		Add_Unique(&mut Candidates, Some(Pointer_Path.display().to_string()));

		if Pointer_Path.exists() {
			if let Ok(Text) = std::fs::read_to_string(&Pointer_Path) {
				if let Ok(JSON) = serde_json::from_str::<Value>(&Text) {
					if Schema_Accepted(&JSON) {
						if let Some(Pointer) =
							Pointer_From_JSON(&JSON, &Pointer_Path, None)

						{
							let Log_Path = Pointer.Log_Path.clone();

							Add_Unique(&mut Candidates, Some(Log_Path.clone()));

							Push_Entry(
								&mut Existing,

								&mut Seen_Paths,

								Make_Entry(
									&Log_Path,

									"pointer",

									true,

									Some(Pointer),
								),
							);
						}
					}
				}
			}
		}

		let Runs_Dir = Path::new(Logs_Dir).join("runs");

		if Runs_Dir.exists() {
			if let Ok(Entries) = std::fs::read_dir(&Runs_Dir) {
				for Entry in Entries.flatten() {
					let Is_Directory = Entry
						.file_type()
						.map(|Kind| Kind.is_dir())
						.unwrap_or(false);

					if !Is_Directory {
						continue;
					}

					let Directory = Entry.path();

					let Metadata_Path = Directory.join("run.json");

					if !Metadata_Path.exists() {
						continue;
					}

					if let Ok(Text) = std::fs::read_to_string(&Metadata_Path) {
						if let Ok(JSON) = serde_json::from_str::<Value>(&Text) {
							if let Some(Pointer) = Pointer_From_JSON(
								&JSON,

								&Metadata_Path,

								Some(&Directory),
							) {
								let Log_Path = Pointer.Log_Path.clone();

								Add_Unique(
									&mut Candidates,

									Some(Log_Path.clone()),
								);

								Push_Entry(
									&mut Existing,

									&mut Seen_Paths,

									Make_Entry(
										&Log_Path,

										"run-directory",

										true,

										Some(Pointer),
									),
								);
							}
						}
					}
				}
			}
		}

		let Legacy =
			Path::new(Logs_Dir).join("exthost.log").display().to_string();

		Add_Unique(&mut Candidates, Some(Legacy.clone()));

		Push_Entry(
			&mut Existing,

			&mut Seen_Paths,

			Make_Entry(&Legacy, "legacy", false, None),
		);
	}

	let Newest = |Source:&str| -> Option<Log_Entry> {
		let mut Best:Option<&Log_Entry> = None;

		for Entry in Existing.iter().filter(|Entry| Entry.Source == Source) {
			let Newer = Best
				.map(|Current| {
					Entry.Modified_Milliseconds > Current.Modified_Milliseconds
				})
				.unwrap_or(true);

			if Newer {
				Best = Some(Entry);
			}
		}

		Best.cloned()
	};

	let Explicit = Newest("explicit");

	let Pointer = Newest("pointer");

	let Run_Directory = Newest("run-directory");

	let Legacy = Newest("legacy");

	let Selected = Explicit.or(Pointer).or(Run_Directory).or(Legacy);

	Located {
		Candidates,

		Existing,

		Logs_Directories,

		Pointer:Selected.as_ref().and_then(|Entry| Entry.Pointer.clone()),

		Run_Scoped:Selected
			.as_ref()
			.map(|Entry| Entry.Run_Scoped)
			.unwrap_or(false),

		Selected:Selected.clone(),

		Source:Selected.map(|Entry| Entry.Source),
	}
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use serde::Serialize;

use serde_json::Value;
