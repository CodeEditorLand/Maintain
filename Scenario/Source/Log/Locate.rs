//! # Scenario::Log::Locate: locate the current extension-host log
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
	pub Explicit_Path: Option<PathBuf>,

	/// Explicit logs directory override.
	pub Logs_Directory: Option<PathBuf>,
}

/// Process environment values the locator reads.
#[derive(Clone, Debug, Default)]
pub struct Environment {
	/// `APPDATA` value.
	pub App_Data: Option<String>,

	/// `LOCALAPPDATA` value.
	pub Local_App_Data: Option<String>,

	/// `TEMP` value.
	pub Temporary: Option<String>,

	/// User profile or home directory.
	pub User_Profile: Option<String>,

	/// `LAND_LOGS_DIRECTORY` value.
	pub Land_Logs_Directory: Option<String>,
}

impl Environment {
	/// Reads the locator environment from the current process.
	pub fn Current() -> Self {
		let Read = |Name: &str| Hosted::Environment::Read::String(Name);

		Self {
			App_Data: Read(Hosted::Environment::Typed::APPDATA),

			Local_App_Data: Read("LOCALAPPDATA"),

			Temporary: Read("TEMP").or_else(|| Read("TMP")),

			User_Profile: Read("USERPROFILE")
				.or_else(|| Read(Hosted::Environment::Typed::HOME)),

			Land_Logs_Directory: Read(Hosted::Environment::Typed::LAND_LOGS_DIR),
		}
	}
}

/// One existing `CocoonInitData.json` candidate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cocoon_Candidate {
	/// Candidate path.
	#[serde(rename = "path")]
	pub Path: String,

	/// File size in bytes.
	#[serde(rename = "size")]
	pub Size: u64,

	/// Modification time in epoch milliseconds.
	#[serde(rename = "modifiedMilliseconds")]
	pub Modified_Milliseconds: u128,

	/// Modification time as UTC RFC 3339 milliseconds.
	#[serde(rename = "modifiedAt")]
	pub Modified_At: String,
}

/// Result of the Cocoon init-data search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Cocoon_Init {
	/// Every candidate path examined, in order.
	#[serde(rename = "candidates")]
	pub Candidates: Vec<String>,

	/// Existing candidates, newest first.
	#[serde(rename = "existing")]
	pub Existing: Vec<Cocoon_Candidate>,

	/// Selected candidate.
	#[serde(rename = "selected")]
	pub Selected: Option<Cocoon_Candidate>,
}

/// Parsed run pointer.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pointer {
	/// Base logs directory recorded by the pointer.
	#[serde(rename = "baseLogsDirectory")]
	pub Base_Logs_Directory: Option<Value>,

	/// Run directory recorded by the pointer.
	#[serde(rename = "directory")]
	pub Directory: Option<Value>,

	/// Header recorded by the pointer.
	#[serde(rename = "header")]
	pub Header: Option<Value>,

	/// Local timestamp recorded by the pointer.
	#[serde(rename = "localTimestamp")]
	pub Local_Timestamp: Option<Value>,

	/// Resolved log path.
	#[serde(rename = "logPath")]
	pub Log_Path: String,

	/// Metadata path recorded by the pointer.
	#[serde(rename = "metadataPath")]
	pub Metadata_Path: Option<Value>,

	/// Parent process identifier.
	#[serde(rename = "parentProcessID")]
	pub Parent_Process_ID: Option<Value>,

	/// Pointer file path.
	#[serde(rename = "pointerPath")]
	pub Pointer_Path: String,

	/// Process identifier.
	#[serde(rename = "processID")]
	pub Process_ID: Option<Value>,

	/// Run identifier.
	#[serde(rename = "runID")]
	pub Run_ID: Option<Value>,

	/// Pointer schema.
	#[serde(rename = "schema")]
	pub Schema: Option<Value>,

	/// Run start timestamp.
	#[serde(rename = "startedAt")]
	pub Started_At: Option<Value>,
}

/// Serialized `[land-run]` header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Header_Value {
	/// First log line.
	#[serde(rename = "firstLine")]
	pub First_Line: String,

	/// Parent process identifier.
	#[serde(rename = "parentPID")]
	pub Parent_PID: u32,

	/// Extension-host process identifier.
	#[serde(rename = "pid")]
	pub PID: u32,

	/// Run identifier.
	#[serde(rename = "runID")]
	pub Run_ID: String,

	/// Optional start timestamp token.
	#[serde(rename = "startedAt")]
	pub Started_At: Option<String>,
}

impl From<super::Header::Header> for Header_Value {
	fn from(Value: super::Header::Header) -> Self {
		Self {
			First_Line: Value.First_Line,

			Parent_PID: Value.Parent_PID,

			PID: Value.PID,

			Run_ID: Value.Run_ID,

			Started_At: Value.Started_At,
		}
	}
}

/// One existing log candidate.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Log_Entry {
	/// Modification time as UTC RFC 3339 milliseconds.
	#[serde(rename = "modifiedAt")]
	pub Modified_At: String,

	/// Modification time in epoch milliseconds.
	#[serde(rename = "modifiedMilliseconds")]
	pub Modified_Milliseconds: u128,

	/// Log path.
	#[serde(rename = "path")]
	pub Path: String,

	/// Parsed `[land-run]` header.
	#[serde(rename = "runMetadata")]
	pub Run_Metadata: Option<Header_Value>,

	/// Whether the log is run-scoped.
	#[serde(rename = "runScoped")]
	pub Run_Scoped: bool,

	/// File size in bytes.
	#[serde(rename = "size")]
	pub Size: u64,

	/// Discovery source: `explicit`, `pointer`, `run-directory` or `legacy`.
	#[serde(rename = "source")]
	pub Source: String,

	/// Pointer that selected this entry, when any.
	#[serde(rename = "pointer", skip_serializing_if = "Option::is_none")]
	pub Pointer: Option<Pointer>,
}

/// Result of one locate call.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Located {
	/// Every candidate path examined, in order.
	#[serde(rename = "candidates")]
	pub Candidates: Vec<String>,

	/// Existing entries, in discovery order.
	#[serde(rename = "existing")]
	pub Existing: Vec<Log_Entry>,

	/// Logs directories examined, in order.
	#[serde(rename = "logsDirectories")]
	pub Logs_Directories: Vec<String>,

	/// Pointer that selected the entry, when any.
	#[serde(rename = "pointer")]
	pub Pointer: Option<Pointer>,

	/// Whether the selected entry is run-scoped.
	#[serde(rename = "runScoped")]
	pub Run_Scoped: bool,

	/// Selected entry.
	#[serde(rename = "selected")]
	pub Selected: Option<Log_Entry>,

	/// Source of the selected entry.
	#[serde(rename = "source")]
	pub Source: Option<String>,
}

/// Application data folders that hold `CocoonInitData.json` or `logs`.
pub const DATA_FOLDERS: [&str; 6] =
	["fiddee.editor.binary", "fiddee", "FIDDEE", ".fiddee", "land", "Code"];

/// Adds a non-empty value once, preserving order.
fn Add_Unique(List: &mut Vec<String>, Value: Option<String>) {
	if let Some(Value) = Value {
		if !Value.is_empty() && !List.contains(&Value) {
			List.push(Value);
		}
	}
}

/// Normalizes a directory to an absolute path spelling.
fn Resolve(Directory: &str) -> String {
	std::path::absolute(Path::new(Directory))
		.map(|Path| Path.display().to_string())
		.unwrap_or_else(|_| Directory.to_string())
}

/// Formats epoch milliseconds as UTC RFC 3339 milliseconds.
fn Iso_Millis(Milliseconds: u128) -> String {
	chrono::DateTime::<chrono::Utc>::from_timestamp_millis(
		Milliseconds.min(i64::MAX as u128) as i64,
	)
	.map(|Value| Value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
	.unwrap_or_default()
}

/// Reads modification time and size of one file.
fn File_Stamp(Path: &Path) -> Option<(u64, u128, String)> {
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
	Explicit_Path: Option<&Path>,

	Environment: &Environment,
) -> Cocoon_Init {
	let mut Candidates: Vec<String> = Vec::new();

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

	let mut Existing: Vec<Cocoon_Candidate> = Vec::new();

	for Candidate in &Candidates {
		if let Some((Size, Milliseconds, Modified_At)) =
			File_Stamp(Path::new(Candidate))
		{
			Existing.push(Cocoon_Candidate {
				Path: Candidate.clone(),

				Size,

				Modified_Milliseconds: Milliseconds,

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
pub fn Is_Run_Scoped_Path(Path: &str) -> bool {
	let Lower = Path.to_ascii_lowercase();

	let Parts: Vec<&str> =
		Lower.split(['\\', '/']).filter(|Part| !Part.is_empty()).collect();

	let Length = Parts.len();

	Length >= 3
		&& Parts[Length - 1] == "exthost.log"
		&& Parts[Length - 3] == "runs"
		&& !Parts[Length - 2].is_empty()
}

/// Finds the first `logsLocation` string value in a JSON document.
fn Find_Logs_Location(Value: &Value, Depth: usize) -> Option<String> {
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
	JSON: &Value,

	Pointer_Path: &Path,

	Fallback_Directory: Option<&Path>,
) -> Option<Pointer> {
	let Pick = |Keys: &[&str]| -> Option<Value> {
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
		Base_Logs_Directory: Pick(&["BaseLogsDirectory"]),

		Directory: Pick(&["Directory"]),

		Header: Pick(&["Header"]),

		Local_Timestamp: Pick(&["LocalTimestamp"]),

		Log_Path,

		Metadata_Path: Pick(&["MetadataPath"]),

		Parent_Process_ID: Pick(&["ParentProcessID", "parentPID"]),

		Pointer_Path: Pointer_Path.display().to_string(),

		Process_ID: Pick(&["ProcessID", "pid"]),

		Run_ID: Pick(&["RunID", "runId"]),

		Schema: Pick(&["Schema", "schema"]),

		Started_At: Pick(&["StartedAt", "startedAt"]),
	})
}

/// Whether the pointer schema is absent or the supported `land.exthost-run/1`.
fn Schema_Accepted(JSON: &Value) -> bool {
	match JSON.get("Schema").or_else(|| JSON.get("schema")) {
		None | Some(Value::Null) => true,

		Some(Value::String(Text)) => Text == "land.exthost-run/1",

		Some(_) => false,
	}
}

/// Builds one existing log entry.
fn Make_Entry(
	FilePath: &str,

	Source: &str,

	Run_Scoped_Extra: bool,

	Pointer: Option<Pointer>,
) -> Option<Log_Entry> {
	let (Size, Milliseconds, Modified_At) = File_Stamp(Path::new(FilePath))?;

	let Header = super::Header::Parse_File(Path::new(FilePath));

	let Run_Scoped =
		Header.is_some() || Run_Scoped_Extra || Is_Run_Scoped_Path(FilePath);

	Some(Log_Entry {
		Modified_At,

		Modified_Milliseconds: Milliseconds,

		Path: FilePath.to_string(),

		Run_Metadata: Header.map(Header_Value::from),

		Run_Scoped,

		Size,

		Source: Source.to_string(),

		Pointer,
	})
}

/// Locates the current extension-host log.
pub fn Fn(Options: &Options, Environment: &Environment) -> Located {
	let mut Candidates: Vec<String> = Vec::new();

	let mut Existing: Vec<Log_Entry> = Vec::new();

	let mut Logs_Directories: Vec<String> = Vec::new();

	let Add_Logs_Dir = |List: &mut Vec<String>, Directory: Option<String>| {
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

	if let Some(Selected) = &Cocoon_Locate(None, Environment).Selected {
		if let Some(JSON) = Read_JSON(Path::new(&Selected.Path)) {
			if let Some(Location) = Find_Logs_Location(&JSON, 0) {
				Add_Logs_Dir(&mut Logs_Directories, Some(Location));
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

	Add_Logs_Dir(
		&mut Logs_Directories,
		Some(
			Path::new(
				&Environment.Temporary.clone().unwrap_or_else(|| {
					std::env::temp_dir().display().to_string()
				}),
			)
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

	let mut Seen_Paths: BBTreeSet<String> = BBTreeSet::new();

	let Push_Entry = |Existing: &mut Vec<Log_Entry>,

	                  Seen_Paths: &mut BBTreeSet<String>,

	                  Entry: Option<Log_Entry>| {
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
			if let Some(JSON) = Read_JSON(&Pointer_Path) {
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

		let Runs_Dir = Path::new(Logs_Dir).join("runs");

		if Runs_Dir.exists() {
			if let Ok(Entries) = std::fs::read_dir(&Runs_Dir) {
				for Entry in Entries.flatten() {
					if !Entry
						.file_type()
						.map(|Kind| Kind.is_dir())
						.unwrap_or(false)
					{
						continue;
					}

					let Directory = Entry.path();

					let Metadata_Path = Directory.join("run.json");

					if !Metadata_Path.exists() {
						continue;
					}

					if let Some(JSON) = Read_JSON(&Metadata_Path) {
						if let Some(Pointer) = Pointer_From_JSON(
							&JSON,
							&Metadata_Path,
							Some(&Directory),
						) {
							let Log_Path = Pointer.Log_Path.clone();

							Add_Unique(&mut Candidates, Some(Log_Path.clone()));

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

		let Legacy =
			Path::new(Logs_Dir).join("exthost.log").display().to_string();

		Add_Unique(&mut Candidates, Some(Legacy.clone()));

		Push_Entry(
			&mut Existing,
			&mut Seen_Paths,
			Make_Entry(&Legacy, "legacy", false, None),
		);
	}

	let Newest = |Source: &str| -> Option<Log_Entry> {
		let mut Best: Option<&Log_Entry> = None;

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

	let Selected = Explicit
		.or(Newest("pointer"))
		.or(Newest("run-directory"))
		.or(Newest("legacy"));

	Located {
		Candidates,

		Existing,

		Logs_Directories,

		Pointer: Selected.as_ref().and_then(|Entry| Entry.Pointer.clone()),

		Run_Scoped: Selected
			.as_ref()
			.map(|Entry| Entry.Run_Scoped)
			.unwrap_or(false),

		Selected: Selected.clone(),

		Source: Selected.map(|Entry| Entry.Source),
	}
}

/// Reads one JSON file, returning `None` when unreadable or malformed.
fn Read_JSON(Path: &Path) -> Option<Value> {
	let Handle = std::fs::File::open(Path).ok()?;

	serde_json::from_reader(std::io::BufReader::new(Handle)).ok()
}

// Canonical ScenarioOptions Container kind (`Body = Options`).
Carrier::Define_Container_Kind!(
	OptionsKind,
	"ScenarioOptions",
	Options,
	Columns = ["Explicit_Path", "Logs_Directory"]
);

/// Canonical Container row for one Options.
pub type OptionsContainer = Carrier::Row<OptionsKind>;

impl Options {
	/// Wraps this Options row as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			String::from("ScenarioOptions"),
			self.clone(),
		)
	}
}

// Canonical ScenarioEnvironment Container kind (`Body = Environment`).
Carrier::Define_Container_Kind!(
	EnvironmentKind,
	"ScenarioEnvironment",
	Environment,
	Columns = [
		"App_Data",
		"Local_App_Data",
		"Temporary",
		"User_Profile",
		"Land_Logs_Directory"
	]
);

/// Canonical Container row for one Environment.
pub type EnvironmentContainer = Carrier::Row<EnvironmentKind>;

impl Environment {
	/// Wraps this Environment row as one canonical Container row.
	pub fn As_Container(&self) -> EnvironmentContainer {
		EnvironmentContainer::From_Body(
			String::from("ScenarioEnvironment"),
			self.clone(),
		)
	}
}

/// Validates one Cocoon_Candidate row: Path is required.
pub fn Validate_Cocoon_Candidate(
	Body: &Cocoon_Candidate,
) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ScenarioCocoon_Candidate: Path is required"));
	}

	Ok(())
}

// Canonical ScenarioCocoon_Candidate Container kind (`Body =
// Cocoon_Candidate`).
Carrier::Define_Container_Kind!(
	Cocoon_CandidateKind,
	"ScenarioCocoon_Candidate",
	Cocoon_Candidate,
	Columns = ["Path", "Size", "Modified_Milliseconds", "Modified_At"],
	Validate = Validate_Cocoon_Candidate
);

/// Canonical Container row for one Cocoon_Candidate.
pub type Cocoon_CandidateContainer = Carrier::Row<Cocoon_CandidateKind>;

impl Cocoon_Candidate {
	/// Wraps this Cocoon_Candidate row as one canonical Container row.
	pub fn As_Container(&self) -> Cocoon_CandidateContainer {
		Cocoon_CandidateContainer::From_Body(
			format!("ScenarioCocoon_Candidate:{}", self.Path),
			self.clone(),
		)
	}
}

// Canonical ScenarioCocoon_Init Container kind (`Body = Cocoon_Init`).
Carrier::Define_Container_Kind!(
	Cocoon_InitKind,
	"ScenarioCocoon_Init",
	Cocoon_Init,
	Columns = ["Candidates", "Existing", "Selected"]
);

/// Canonical Container row for one Cocoon_Init.
pub type Cocoon_InitContainer = Carrier::Row<Cocoon_InitKind>;

impl Cocoon_Init {
	/// Wraps this Cocoon_Init row as one canonical Container row.
	pub fn As_Container(&self) -> Cocoon_InitContainer {
		Cocoon_InitContainer::From_Body(
			String::from("ScenarioCocoon_Init"),
			self.clone(),
		)
	}
}

/// Validates one Pointer row: Log_Path is required.
pub fn Validate_Pointer(Body: &Pointer) -> Result<(), String> {
	if Body.Log_Path.trim().is_empty() {
		return Err(String::from("ScenarioPointer: Log_Path is required"));
	}

	Ok(())
}

// Canonical ScenarioPointer Container kind (`Body = Pointer`).
Carrier::Define_Container_Kind!(
	PointerKind,
	"ScenarioPointer",
	Pointer,
	Columns = [
		"Base_Logs_Directory",
		"Directory",
		"Header",
		"Local_Timestamp",
		"Log_Path",
		"Metadata_Path",
		"Parent_Process_ID",
		"Pointer_Path",
		"Process_ID",
		"Run_ID",
		"Schema",
		"Started_At"
	],
	Validate = Validate_Pointer
);

/// Canonical Container row for one Pointer.
pub type PointerContainer = Carrier::Row<PointerKind>;

impl Pointer {
	/// Wraps this Pointer row as one canonical Container row.
	pub fn As_Container(&self) -> PointerContainer {
		PointerContainer::From_Body(
			format!("ScenarioPointer:{}", self.Log_Path),
			self.clone(),
		)
	}
}

/// Validates one Header_Value row: First_Line is required.
pub fn Validate_Header_Value(Body: &Header_Value) -> Result<(), String> {
	if Body.First_Line.trim().is_empty() {
		return Err(String::from(
			"ScenarioHeader_Value: First_Line is required",
		));
	}

	Ok(())
}

// Canonical ScenarioHeader_Value Container kind (`Body = Header_Value`).
Carrier::Define_Container_Kind!(
	Header_ValueKind,
	"ScenarioHeader_Value",
	Header_Value,
	Columns = ["First_Line", "Parent_PID", "PID", "Run_ID", "Started_At"],
	Validate = Validate_Header_Value
);

/// Canonical Container row for one Header_Value.
pub type Header_ValueContainer = Carrier::Row<Header_ValueKind>;

impl Header_Value {
	/// Wraps this Header_Value row as one canonical Container row.
	pub fn As_Container(&self) -> Header_ValueContainer {
		Header_ValueContainer::From_Body(
			format!("ScenarioHeader_Value:{}", self.First_Line),
			self.clone(),
		)
	}
}

/// Validates one Log_Entry row: Path is required.
pub fn Validate_Log_Entry(Body: &Log_Entry) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ScenarioLog_Entry: Path is required"));
	}

	Ok(())
}

// Canonical ScenarioLog_Entry Container kind (`Body = Log_Entry`).
Carrier::Define_Container_Kind!(
	Log_EntryKind,
	"ScenarioLog_Entry",
	Log_Entry,
	Columns = [
		"Modified_At",
		"Modified_Milliseconds",
		"Path",
		"Run_Metadata",
		"Run_Scoped",
		"Size",
		"Source",
		"Pointer"
	],
	Validate = Validate_Log_Entry
);

/// Canonical Container row for one Log_Entry.
pub type Log_EntryContainer = Carrier::Row<Log_EntryKind>;

impl Log_Entry {
	/// Wraps this Log_Entry row as one canonical Container row.
	pub fn As_Container(&self) -> Log_EntryContainer {
		Log_EntryContainer::From_Body(
			format!("ScenarioLog_Entry:{}", self.Path),
			self.clone(),
		)
	}
}

// Canonical ScenarioLocated Container kind (`Body = Located`).
Carrier::Define_Container_Kind!(
	LocatedKind,
	"ScenarioLocated",
	Located,
	Columns = [
		"Candidates",
		"Existing",
		"Logs_Directories",
		"Pointer",
		"Run_Scoped",
		"Selected",
		"Source"
	]
);

/// Canonical Container row for one Located.
pub type LocatedContainer = Carrier::Row<LocatedKind>;

impl Located {
	/// Wraps this Located row as one canonical Container row.
	pub fn As_Container(&self) -> LocatedContainer {
		LocatedContainer::From_Body(
			format!("ScenarioLocated:{}", self.Run_Scoped),
			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use serde::Serialize;
use serde_json::Value;
