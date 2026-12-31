//! # Scenario::Log::Analyze: count extension-host log evidence
//!
//! ## Contract
//!
//! - `Analyze(Path, Text, Run_Scoped, Run_ID) -> Analysis`: counts duplicate
//!   registrations, relay timeouts, document retrieval failures, provider
//!   failures, extension activations, error lines and `vscode.lock` noise for
//!   the latest run segment and for the whole file, with the same rules as the
//!   external Node `analyzeExtensionHostLog`.
//! - A run-scoped log starts at line 1; a legacy log starts at its last
//!   `Extension host with pid <n> started` line.
//! - `Activated_Extensions` maps each of the seven pinned extension identifiers
//!   to its activation events in the latest run.
//! - `MUST` stay dependency-free (`std` only) so the analyzer can be compared
//!   with the Node core in an extracted harness.
//!
//! ## Limits
//!
//! - Reads only the supplied text; locating and reading the file belong to
//!   `Log::Locate` and `Log::Slice`.

/// One activation event found by the analyzer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activation {
	/// Extension identifier.
	pub Extension:String,

	/// Startup flag text as logged.
	pub Startup:String,

	/// Activation event name.
	pub Activation_Event:String,

	/// First 23 characters of the line.
	pub Timestamp:String,
}

/// Counts over one line range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counts {
	/// Duplicate registration count.
	pub Already_Registered_Count:usize,

	/// Duplicate registrations by extension or line sample.
	pub Already_Registered_By_Extension:BBTreeMap<String, usize>,

	/// Relay timeout count.
	pub Relay_Timeout_Count:usize,

	/// Relay timeouts by method or line sample.
	pub Relay_Timeouts_By_Method:BBTreeMap<String, usize>,

	/// Document retrieval failure count.
	pub Document_Retrieval_Failure_Count:usize,

	/// Document retrieval failures by URI or line sample.
	pub Document_Retrieval_By_URI:BBTreeMap<String, usize>,

	/// Provider failure count.
	pub Provider_Failed_Count:usize,

	/// Provider failures by extension or line sample.
	pub Provider_Failed_By_Extension:BBTreeMap<String, usize>,

	/// Error line count.
	pub Error_Line_Count:usize,

	/// `vscode.lock` EEXIST noise count.
	pub Lock_Exists_Noise:usize,

	/// Activation events in the range.
	pub Activation_Events:Vec<Activation>,
}

/// Counts over the whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Whole_Counts {
	/// Duplicate registration count.
	pub Already_Registered_Count:usize,

	/// Duplicate registrations by extension or line sample.
	pub Already_Registered_By_Extension:BBTreeMap<String, usize>,

	/// Relay timeout count.
	pub Relay_Timeout_Count:usize,

	/// Relay timeouts by method or line sample.
	pub Relay_Timeouts_By_Method:BBTreeMap<String, usize>,

	/// Document retrieval failure count.
	pub Document_Retrieval_Failure_Count:usize,

	/// Document retrieval failures by URI or line sample.
	pub Document_Retrieval_By_URI:BBTreeMap<String, usize>,

	/// Provider failure count.
	pub Provider_Failed_Count:usize,

	/// Provider failures by extension or line sample.
	pub Provider_Failed_By_Extension:BBTreeMap<String, usize>,

	/// Error line count.
	pub Error_Line_Count:usize,
}

/// Analysis of one extension-host log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
	/// Whether the log text was present.
	pub Present:bool,

	/// Log path.
	pub Path:String,

	/// Text length in UTF-16 code units, matching JavaScript string length.
	pub Bytes:usize,

	/// Total line count.
	pub Total_Lines:usize,

	/// Whether the log is run-scoped.
	pub Run_Scoped:bool,

	/// One-based line number where the analyzed run starts.
	pub Latest_Run_Start_Line:usize,

	/// Run identifier for a run-scoped log, or the start timestamp.
	pub Latest_Run_Started_At:Option<String>,

	/// Counts over the latest run.
	pub Latest_Run:Counts,

	/// Activated extension events for the seven pinned identifiers.
	pub Activated_Extensions:BBTreeMap<String, Vec<Activation>>,

	/// Counts over the whole file.
	pub Whole_File:Whole_Counts,
}

/// The seven pinned extension identifiers tracked by the analyzer.
pub const TARGET_EXTENSIONS:[&str; 7] = [
	"ms-vscode.js-debug",
	"ms-vscode.js-debug-companion",
	"ms-vscode.vscode-js-profile-table",
	"vscode.mermaid-markdown-features",
	"vscode.pdf-preview",
	"vscode.git",
	"vscode.npm",
];

/// Bounds text to `Limit` characters.
fn Truncate(Text:&str, Limit:usize) -> String {
	Text.chars().take(Limit).collect()
}

/// Adds one value to a sorted count map.
fn Count(Map:&mut BBTreeMap<String, usize>, Value:String) {
	*Map.entry(Value).or_insert(0) += 1;
}

/// Extracts the first quoted value between `Start` and `End` markers.
fn Between<'A>(Text:&'A str, Start:&str, End:&str) -> Option<&'A str> {
	let Position = Text.find(Start)?;

	let Rest = &Text[Position + Start.len()..];

	let Close = Rest.find(End)?;

	Some(&Rest[..Close])
}

/// Extracts the extension name from `[<name>] provider FAILED`.
fn Provider_Extension(Line:&str) -> Option<&str> {
	let Close = Line.find("] provider FAILED")?;

	let Open = Line[..Close].rfind('[')?;

	Some(&Line[Open + 1..Close])
}

/// Extracts the first token of ASCII word characters after a marker.
fn Word_After<'A>(Text:&'A str, Marker:&str) -> Option<&'A str> {
	let Position = Text.find(Marker)?;

	let Rest = &Text[Position + Marker.len()..];

	let Count = Rest
		.bytes()
		.take_while(|Value| Value.is_ascii_alphanumeric() || *Value == b'_')
		.count();

	if Count == 0 { None } else { Some(&Rest[..Count]) }
}

/// Extracts the first token after a marker until whitespace, `"` or `'`.
fn Token_After<'A>(Text:&'A str, Marker:&str) -> Option<&'A str> {
	let Position = Text.find(Marker)?;

	let Rest = &Text[Position + Marker.len()..];

	let Count = Rest
		.bytes()
		.take_while(|Value| {
			!Value.is_ascii_whitespace() && *Value != b'"' && *Value != b'\''
		})
		.count();

	if Count == 0 { None } else { Some(&Rest[..Count]) }
}

/// Parses one activation line in the analyzer's looser shape.
fn Parse_Activation(Line:&str) -> Option<Activation> {
	let Marker = "ExtensionService#_doActivateExtension";

	let Position = Line.find(Marker)?;

	let Rest = &Line[Position + Marker.len()..];

	let Rest = Rest.trim_start();

	let Extension_Count = Rest
		.bytes()
		.take_while(|Value| *Value != b',' && !Value.is_ascii_whitespace())
		.count();

	if Extension_Count == 0 {
		return None;
	}

	let Extension = &Rest[..Extension_Count];

	let Rest = Rest[Extension_Count..].trim_start();

	let Rest = Rest.strip_prefix(',')?.trim_start();

	let Rest = Rest.strip_prefix("startup:")?.trim_start();

	let Startup_Count = Rest
		.bytes()
		.take_while(|Value| Value.is_ascii_alphanumeric() || *Value == b'_')
		.count();

	if Startup_Count == 0 {
		return None;
	}

	let Startup = &Rest[..Startup_Count];

	let Rest = Rest[Startup_Count..].trim_start();

	let Rest = Rest.strip_prefix(',')?.trim_start();

	let Rest = Rest.strip_prefix("activationEvent:")?.trim_start();

	let Rest = Rest.strip_prefix('\'')?;

	let Close = Rest.find('\'')?;

	Some(Activation {
		Extension:Extension.to_string(),

		Startup:Startup.to_string(),

		Activation_Event:Rest[..Close].to_string(),

		Timestamp:Truncate(Line, 23),
	})
}

/// Whether a line carries the `vscode.lock` EEXIST noise.
fn Is_Lock_Exists_Noise(Line:&str) -> bool {
	let Marker = "EEXIST: file already exists, open '";

	let Some(Position) = Line.find(Marker) else {
		return false;
	};

	Line[Position + Marker.len()..].contains("vscode.lock'")
}

/// Collects the counts for one line range.
fn Collect(Source_Lines:&[&str]) -> Counts {
	let mut Already_Registered:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Relay_Timeouts:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Document_Retrieval:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Provider_Failed:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Activation_Events:Vec<Activation> = Vec::new();

	let mut Error_Line_Count = 0usize;

	let mut Lock_Exists_Noise = 0usize;

	for Line in Source_Lines {
		if Line.to_ascii_lowercase().contains("is already registered") {
			Count(
				&mut Already_Registered,
				Between(Line, "Extension `", "` is already registered")
					.or_else(|| {
						Between(Line, "Extension '", "' is already registered")
					})
					.map(str::to_string)
					.unwrap_or_else(|| Truncate(Line.trim(), 160)),
			);
		}

		if Line.contains("Relay:Timeout") {
			Count(
				&mut Relay_Timeouts,
				Token_After(Line, "Relay:Timeout:")
					.map(str::to_string)
					.unwrap_or_else(|| Truncate(Line.trim(), 200)),
			);
		}

		if Line.contains("Unable to retrieve document from URI") {
			Count(
				&mut Document_Retrieval,
				Between(Line, "Unable to retrieve document from URI '", "'")
					.map(str::to_string)
					.unwrap_or_else(|| Truncate(Line.trim(), 160)),
			);
		}

		if Line.contains("provider FAILED") {
			Count(
				&mut Provider_Failed,
				Provider_Extension(Line)
					.map(str::to_string)
					.unwrap_or_else(|| Truncate(Line.trim(), 160)),
			);
		}

		if let Some(Event) = Parse_Activation(Line) {
			Activation_Events.push(Event);
		}

		if Line.contains(" [error] ") {
			Error_Line_Count += 1;
		}

		if Is_Lock_Exists_Noise(Line) {
			Lock_Exists_Noise += 1;
		}
	}

	Counts {
		Already_Registered_Count:Already_Registered.values().sum(),

		Already_Registered_By_Extension:Already_Registered,

		Relay_Timeout_Count:Relay_Timeouts.values().sum(),

		Relay_Timeouts_By_Method:Relay_Timeouts,

		Document_Retrieval_Failure_Count:Document_Retrieval.values().sum(),

		Document_Retrieval_By_URI:Document_Retrieval,

		Provider_Failed_Count:Provider_Failed.values().sum(),

		Provider_Failed_By_Extension:Provider_Failed,

		Error_Line_Count,

		Lock_Exists_Noise,

		Activation_Events,
	}
}

/// Analyzes one extension-host log text.
pub fn Analyze(
	Path:&str,

	Text:&str,

	Run_Scoped:bool,

	Run_ID:Option<&str>,
) -> Analysis {
	let Lines:Vec<&str> = Text
		.split('\n')
		.map(|Line| Line.strip_suffix('\r').unwrap_or(Line))
		.collect();

	let mut Last_Start:Option<usize> = None;

	if !Run_Scoped {
		for Index in (0..Lines.len()).rev() {
			if super::Segment::Is_Host_Started(Lines[Index]) {
				Last_Start = Some(Index);

				break;
			}
		}
	}

	let From_Line = if Run_Scoped { 0 } else { Last_Start.unwrap_or(0) };

	let Latest = Collect(&Lines[From_Line..]);

	let Whole = Collect(&Lines);

	let mut Activated_Extensions:BBTreeMap<String, Vec<Activation>> =
		BBTreeMap::new();

	for Identifier in TARGET_EXTENSIONS {
		let Events:Vec<Activation> = Latest
			.Activation_Events
			.iter()
			.filter(|Event| Event.Extension == Identifier)
			.cloned()
			.collect();

		Activated_Extensions.insert(Identifier.to_string(), Events);
	}

	let Latest_Run_Started_At = if Run_Scoped {
		Run_ID
			.map(str::to_string)
			.or_else(|| Lines.first().map(|Line| Truncate(Line, 80)))
	} else {
		Last_Start.map(|Index| Truncate(Lines[Index], 23))
	};

	Analysis {
		Present:true,

		Path:Path.to_string(),

		Bytes:Text.encode_utf16().count(),

		Total_Lines:Lines.len(),

		Run_Scoped,

		Latest_Run_Start_Line:From_Line + 1,

		Latest_Run_Started_At,

		Latest_Run:Latest,

		Activated_Extensions,

		Whole_File:Whole_Counts {
			Already_Registered_Count:Whole.Already_Registered_Count,

			Already_Registered_By_Extension:Whole
				.Already_Registered_By_Extension,

			Relay_Timeout_Count:Whole.Relay_Timeout_Count,

			Relay_Timeouts_By_Method:Whole.Relay_Timeouts_By_Method,

			Document_Retrieval_Failure_Count:Whole
				.Document_Retrieval_Failure_Count,

			Document_Retrieval_By_URI:Whole.Document_Retrieval_By_URI,

			Provider_Failed_Count:Whole.Provider_Failed_Count,

			Provider_Failed_By_Extension:Whole.Provider_Failed_By_Extension,

			Error_Line_Count:Whole.Error_Line_Count,
		},
	}
}

/// Reads and analyzes the log at `Path`; a missing file is `Present: false`.
pub fn File(Path:&Path, Run_Scoped:bool, Run_ID:Option<&str>) -> Analysis {
	let Display = Path.display().to_string();

	match std::fs::read_to_string(Path) {
		Ok(Text) => Analyze(&Display, &Text, Run_Scoped, Run_ID),

		Err(_) => {
			Analysis {
				Present:false,

				Path:Display,

				Bytes:0,

				Total_Lines:0,

				Run_Scoped,

				Latest_Run_Start_Line:1,

				Latest_Run_Started_At:None,

				Latest_Run:Collect(&[]),

				Activated_Extensions:BBTreeMap::new(),

				Whole_File:Whole_Counts {
					Already_Registered_Count:0,

					Already_Registered_By_Extension:BBTreeMap::new(),

					Relay_Timeout_Count:0,

					Relay_Timeouts_By_Method:BBTreeMap::new(),

					Document_Retrieval_Failure_Count:0,

					Document_Retrieval_By_URI:BBTreeMap::new(),

					Provider_Failed_Count:0,

					Provider_Failed_By_Extension:BBTreeMap::new(),

					Error_Line_Count:0,
				},
			}
		},
	}
}


/// Validates one Activation row: Extension is required.
pub fn Validate_Activation(Body:&Activation) -> Result<(), String> {
	if Body.Extension.trim().is_empty() {
		return Err(String::from("ScenarioActivation: Extension is required"));
	}

	Ok(())
}

/// Canonical ScenarioActivation Container kind (`Body = Activation`).
Carrier::Define_Container_Kind!(
	ActivationKind,
	"ScenarioActivation",
	Activation,
	Columns = ["Extension", "Startup", "Activation_Event", "Timestamp"],
	Validate = Validate_Activation
);
/// Canonical Container row for one Activation.
pub type ActivationContainer = Carrier::Row<ActivationKind>;

impl Activation {
	/// Wraps this Activation row as one canonical Container row.
	pub fn As_Container(&self) -> ActivationContainer {
		ActivationContainer::From_Body(format!("ScenarioActivation:{}", self.Extension), self.clone())
	}
}

/// Canonical ScenarioCounts Container kind (`Body = Counts`).
Carrier::Define_Container_Kind!(
	CountsKind,
	"ScenarioCounts",
	Counts,
	Columns = ["Already_Registered_Count", "Already_Registered_By_Extension", "Relay_Timeout_Count", "Relay_Timeouts_By_Method", "Document_Retrieval_Failure_Count", "Document_Retrieval_By_URI", "Provider_Failed_Count", "Provider_Failed_By_Extension", "Error_Line_Count", "Lock_Exists_Noise", "Activation_Events"]
);
/// Canonical Container row for one Counts.
pub type CountsContainer = Carrier::Row<CountsKind>;

impl Counts {
	/// Wraps this Counts row as one canonical Container row.
	pub fn As_Container(&self) -> CountsContainer {
		CountsContainer::From_Body(format!("ScenarioCounts:{}", self.Already_Registered_Count), self.clone())
	}
}

/// Canonical ScenarioWhole_Counts Container kind (`Body = Whole_Counts`).
Carrier::Define_Container_Kind!(
	Whole_CountsKind,
	"ScenarioWhole_Counts",
	Whole_Counts,
	Columns = ["Already_Registered_Count", "Already_Registered_By_Extension", "Relay_Timeout_Count", "Relay_Timeouts_By_Method", "Document_Retrieval_Failure_Count", "Document_Retrieval_By_URI", "Provider_Failed_Count", "Provider_Failed_By_Extension", "Error_Line_Count"]
);
/// Canonical Container row for one Whole_Counts.
pub type Whole_CountsContainer = Carrier::Row<Whole_CountsKind>;

impl Whole_Counts {
	/// Wraps this Whole_Counts row as one canonical Container row.
	pub fn As_Container(&self) -> Whole_CountsContainer {
		Whole_CountsContainer::From_Body(format!("ScenarioWhole_Counts:{}", self.Already_Registered_Count), self.clone())
	}
}

/// Validates one Analysis row: Path is required.
pub fn Validate_Analysis(Body:&Analysis) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ScenarioAnalysis: Path is required"));
	}

	Ok(())
}

/// Canonical ScenarioAnalysis Container kind (`Body = Analysis`).
Carrier::Define_Container_Kind!(
	AnalysisKind,
	"ScenarioAnalysis",
	Analysis,
	Columns = ["Present", "Path", "Bytes", "Total_Lines", "Run_Scoped", "Latest_Run_Start_Line", "Latest_Run_Started_At", "Latest_Run", "Activated_Extensions", "Whole_File"],
	Validate = Validate_Analysis
);
/// Canonical Container row for one Analysis.
pub type AnalysisContainer = Carrier::Row<AnalysisKind>;

impl Analysis {
	/// Wraps this Analysis row as one canonical Container row.
	pub fn As_Container(&self) -> AnalysisContainer {
		AnalysisContainer::From_Body(format!("ScenarioAnalysis:{}", self.Path), self.clone())
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;