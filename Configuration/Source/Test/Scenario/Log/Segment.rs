//! # Test::Scenario::Log::Segment: parse the last extension-host run segment
//!
//! ## Contract
//!
//! - `Parse(Text, Maximum_Samples) -> Segment`: finds the LAST `Extension host
//!   with pid <n> started` line, parses that segment and returns the same facts
//!   as the external Node `parseExtensionHostLogSegment`: start line, line
//!   count, eager activation, activation events and identifiers, failed
//!   activations (with proposal and declares details), proposal violations,
//!   provider failures (git and other), duplicate registrations, distinct error
//!   lines and the git and Prettier error counts.
//! - `Strip_Prefix(Line) -> String`: removes the `YYYY-MM-DD HH:MM:SS.mmm
//!   [level] ` prefix when present.
//! - A log without a start line returns `Found: false` and zero counts.
//! - Sample lists are bounded (`Maximum_Samples`, activation events 200); the
//!   error counts are always totals over the full segment.
//! - `MUST` stay dependency-free (`std` only) so the parser can be compared
//!   byte-for-byte with the Node core in an extracted harness.
//!
//! ## Limits
//!
//! - Recognizes the pinned VS Code log line shapes only; an unrecognized line
//!   is ignored.
//! - Timestamps are kept as the 23-character text the log carries.

/// One parsed extension-host start line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {

	/// Start timestamp text.
	pub Timestamp:String,

	/// Extension-host process identifier.
	pub Process_ID:u32,
}

/// One extension activation line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activation_Event {

	/// Line timestamp.
	pub Timestamp:String,

	/// Extension identifier.
	pub Extension:String,

	/// Whether the activation was a startup activation.
	pub Startup:bool,

	/// Activation event name.
	pub Activation_Event:String,

	/// Optional root cause token.
	pub Root_Cause:Option<String>,
}

/// One failed activation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failed_Activation {

	/// Line timestamp.
	pub Timestamp:String,

	/// Extension identifier.
	pub Extension:String,

	/// First non-empty detail line without its log prefix.
	pub Message:String,

	/// Optional proposal name named in the detail.
	pub Proposal:Option<String>,

	/// Optional `declares: [...]` content.
	pub Declares:Option<String>,
}

/// One provider failure line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provider_Failure {

	/// Line timestamp.
	pub Timestamp:String,

	/// Error text after the `[error] ` prefix.
	pub Text:String,

	/// Next log line without its prefix.
	pub Next_Line:String,
}

/// One duplicate registration line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duplicate_Registration {

	/// Optional line timestamp.
	pub Timestamp:Option<String>,

	/// Extension identifier.
	pub Extension:String,

	/// Line text without its prefix.
	pub Text:String,
}

/// One distinct proposal violation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal_Violation {

	/// Extension identifier.
	pub Extension:String,

	/// Proposal name.
	pub Proposal:String,

	/// Optional line timestamp.
	pub Timestamp:Option<String>,
}

/// One distinct error line and its occurrence count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error_Line {

	/// Error message after the `[error] ` prefix.
	pub Text:String,

	/// Occurrences in the segment.
	pub Count:usize,
}

/// Parsed facts of the last extension-host run segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {

	/// Whether a start line was found.
	pub Found:bool,

	/// Parsed start line.
	pub Start:Option<Start>,

	/// Number of lines from the start line to the end of the text.
	pub Line_Count:usize,

	/// One-based line number of the segment start.
	pub Segment_Start_Line:Option<usize>,

	/// Whether eager extensions were reported active.
	pub Eager_Activated:bool,

	/// Activation events, bounded to 200.
	pub Activation_Events:Vec<Activation_Event>,

	/// Distinct activated extension identifiers in first-seen order.
	pub Activation_Extension_IDs:Vec<String>,

	/// Failed activations, bounded to the sample limit.
	pub Failed_Activations:Vec<Failed_Activation>,

	/// Proposal violations, bounded to the sample limit.
	pub Proposal_Violations:Vec<Proposal_Violation>,

	/// Provider failures, bounded to the sample limit.
	pub Provider_Failures:Vec<Provider_Failure>,

	/// Git provider failures, bounded to the sample limit.
	pub Git_Provider_Failures:Vec<Provider_Failure>,

	/// Non-git provider failures, bounded to the sample limit.
	pub Other_Provider_Failures:Vec<Provider_Failure>,

	/// Duplicate registrations, bounded to the sample limit.
	pub Duplicate_Registrations:Vec<Duplicate_Registration>,

	/// Distinct error lines, bounded to the sample limit.
	pub Error_Lines:Vec<Error_Line>,

	/// Total error lines including provider failures.
	pub Error_Line_Count:usize,

	/// Error lines that name `vscode.git`.
	pub Git_Error_Line_Count:usize,

	/// Error lines that name `prettier`.
	pub Prettier_Error_Line_Count:usize,
}

impl Segment {

	/// An empty segment for a log without a start line.
	pub fn Empty() -> Self {
		Self {
			Found:false,

			Start:None,

			Line_Count:0,

			Segment_Start_Line:None,

			Eager_Activated:false,

			Activation_Events:Vec::new(),

			Activation_Extension_IDs:Vec::new(),

			Failed_Activations:Vec::new(),

			Proposal_Violations:Vec::new(),

			Provider_Failures:Vec::new(),

			Git_Provider_Failures:Vec::new(),

			Other_Provider_Failures:Vec::new(),

			Duplicate_Registrations:Vec::new(),

			Error_Lines:Vec::new(),

			Error_Line_Count:0,

			Git_Error_Line_Count:0,

			Prettier_Error_Line_Count:0,
		}
	}
}

/// The 23-character `YYYY-MM-DD HH:MM:SS.mmm` timestamp prefix, when present.
pub fn Timestamp_Prefix(Line:&str) -> Option<&str> {

	let Bytes = Line.as_bytes();

	if Bytes.len() < 23 {
		return None;
	}

	let Shape = |Index:usize, Expected:u8| Bytes[Index] == Expected;

	let Digits = |Start:usize, End:usize| {
		Bytes[Start..End].iter().all(u8::is_ascii_digit)
	};

	if !Digits(0, 4)

		|| !Shape(4, b'-')

		|| !Digits(5, 7)

		|| !Shape(7, b'-')

		|| !Digits(8, 10)

		|| !Shape(10, b' ')

		|| !Digits(11, 13)

		|| !Shape(13, b':')

		|| !Digits(14, 16)

		|| !Shape(16, b':')

		|| !Digits(17, 19)

		|| !Shape(19, b'.')

		|| !Digits(20, 23)

	{
		return None;
	}

	Some(&Line[..23])
}

/// Removes the timestamp and `[level] ` prefix from one log line.
pub fn Strip_Prefix(Line:&str) -> String {

	let Some(Timestamp) = Timestamp_Prefix(Line) else {
		return Line.to_string();
	};

	let Rest = &Line[Timestamp.len()..];

	let Some(After_Bracket) = Rest.strip_prefix(" [") else {
		return Line.to_string();
	};

	let Some(Close) = After_Bracket.find(']') else {
		return Line.to_string();
	};

	let Level = &After_Bracket[..Close];

	if Level.is_empty()

		|| !Level.bytes().all(|Value| Value.is_ascii_lowercase())

	{
		return Line.to_string();
	}

	let After_Level = &After_Bracket[Close + 1..];

	After_Level.strip_prefix(' ').unwrap_or(After_Level).to_string()
}

/// Whether one line reports that an extension host started.
pub fn Is_Host_Started(Line:&str) -> bool {

	let Some(Position) = Line.find("Extension host with pid ") else {
		return false;
	};

	let Rest = &Line[Position + "Extension host with pid ".len()..];

	let Digits = Rest.bytes().take_while(u8::is_ascii_digit).count();

	Digits > 0 && Rest[Digits..].starts_with(" started")
}

/// Bounds text to `Limit` characters.
pub fn Truncate(Text:&str, Limit:usize) -> String {

	Text.chars().take(Limit).collect()
}

/// The first `Limit` characters of one line.
fn Head(Line:&str, Limit:usize) -> String { Truncate(Line, Limit) }

/// Parses one start line.
fn Parse_Start(Line:&str) -> Option<Start> {

	let Timestamp = Timestamp_Prefix(Line)?;

	let Rest = Line[Timestamp.len()..]
		.strip_prefix(" [info] Extension host with pid ")?;

	let Digits = Rest.bytes().take_while(u8::is_ascii_digit).count();

	if Digits == 0 || !Rest[Digits..].starts_with(" started") {
		return None;
	}

	Some(Start {
		Timestamp:Timestamp.to_string(),

		Process_ID:Rest[..Digits].parse::<u32>().ok()?,
	})
}

/// Parses one activation line.
fn Parse_Activation(Line:&str) -> Option<Activation_Event> {

	let Timestamp = Timestamp_Prefix(Line)?;

	let Rest = Line[Timestamp.len()..]
		.strip_prefix(" [info] ExtensionService#_doActivateExtension ")?;

	let (Extension, Rest) = Rest.split_once(", startup: ")?;

	let (Startup_Text, Rest) = Rest.split_once(", activationEvent: '")?;

	let Startup = match Startup_Text {
		"true" => true,

		"false" => false,

		_ => return None,
	};

	let (Event, Rest) = Rest.split_once('\'')?;

	let Root_Cause = Rest
		.strip_prefix(", root cause: ")
		.and_then(|Tail| {
			Tail.split(|Value:char| Value == ',' || Value.is_whitespace())
				.next()
		})
		.filter(|Value| !Value.is_empty())
		.map(str::to_string);

	Some(Activation_Event {
		Timestamp:Timestamp.to_string(),

		Extension:Extension.trim().to_string(),

		Startup,

		Activation_Event:Event.to_string(),

		Root_Cause,
	})
}

/// Parses one failed-activation header line.
fn Parse_Failure(Line:&str) -> Option<(String, String)> {

	let Timestamp = Timestamp_Prefix(Line)?;

	let Rest = Line[Timestamp.len()..]
		.strip_prefix(" [error] Activating extension ")?;

	let Marker = " failed due to an error:";

	let Position = Rest.find(Marker)?;

	let Extension = Rest[..Position].trim();

	if Extension.is_empty() {
		return None;
	}

	Some((Timestamp.to_string(), Extension.to_string()))
}

/// Extracts the first `CANNOT use API proposal: <name>` name from detail text.
fn Extract_Proposal(Text:&str) -> Option<String> {

	let Marker = "CANNOT use API proposal: ";

	let Position = Text.find(Marker)?;

	let Rest = &Text[Position + Marker.len()..];

	let Count = Rest
		.bytes()
		.take_while(|Value| Value.is_ascii_alphanumeric() || *Value == b'_')
		.count();

	if Count == 0 { None } else { Some(Rest[..Count].to_string()) }
}

/// Extracts the first `declares: [...]` content from detail text.
fn Extract_Declares(Text:&str) -> Option<String> {

	let Marker = "declares: [";

	let Position = Text.find(Marker)?;

	let Rest = &Text[Position + Marker.len()..];

	let Close = Rest.find(']')?;

	Some(Rest[..Close].to_string())
}

/// Parses one duplicate-registration line.
fn Parse_Duplicate(Line:&str) -> Option<(Option<String>, String)> {

	let Marker = "Extension '";

	let Position = Line.find(Marker)?;

	let Rest = &Line[Position + Marker.len()..];

	let (Extension, _) = Rest.split_once("' is already registered")?;

	Some((Timestamp_Prefix(Line).map(str::to_string), Extension.to_string()))
}

/// Parses one proposal-violation line.
fn Parse_Proposal_Violation(Line:&str) -> Option<(String, String)> {

	let Marker = "Extension '";

	let Position = Line.find(Marker)?;

	let Rest = &Line[Position + Marker.len()..];

	let (Extension, After) = Rest.split_once("' CANNOT use API proposal: ")?;

	let Count = After
		.bytes()
		.take_while(|Value| Value.is_ascii_alphanumeric() || *Value == b'_')
		.count();

	if Count == 0 {
		return None;
	}

	Some((Extension.to_string(), After[..Count].to_string()))
}

/// Whether one line starts a new timestamped log record.
fn Starts_Log_Line(Line:&str) -> bool {

	Timestamp_Prefix(Line)
		.map(|Timestamp| Line[Timestamp.len()..].starts_with(" ["))
		.unwrap_or(false)
}

/// Whether text names the git extension, folding ASCII case.
fn Mentions_Git(Text:&str) -> bool {

	Text.to_ascii_lowercase().contains("vscode.git")
}

/// Whether text names Prettier, folding ASCII case.
fn Mentions_Prettier(Text:&str) -> bool {

	Text.to_ascii_lowercase().contains("prettier")
}

/// Parses the last extension-host run segment of `Text`.
pub fn Parse(Text:&str, Maximum_Samples:usize) -> Segment {

	let Text = Text.strip_prefix('\u{FEFF}').unwrap_or(Text);

	let All_Lines:Vec<&str> = Text
		.split('\n')
		.map(|Line| Line.strip_suffix('\r').unwrap_or(Line))
		.collect();

	let mut Start_Index:Option<usize> = None;

	for Index in (0..All_Lines.len()).rev() {
		if Is_Host_Started(All_Lines[Index]) {
			Start_Index = Some(Index);

			break;
		}
	}

	let Some(Start_Index) = Start_Index else {
		return Segment::Empty();
	};

	let Lines = &All_Lines[Start_Index..];

	let mut Activation_Events:Vec<Activation_Event> = Vec::new();

	let mut Activation_IDs:Vec<String> = Vec::new();

	let mut Failed_Activations:Vec<Failed_Activation> = Vec::new();

	let mut Proposal_Violations:Vec<Proposal_Violation> = Vec::new();

	let mut Proposal_Keys:Vec<String> = Vec::new();

	let mut Provider_Failures:Vec<Provider_Failure> = Vec::new();

	let mut Git_Provider_Failures:Vec<Provider_Failure> = Vec::new();

	let mut Other_Provider_Failures:Vec<Provider_Failure> = Vec::new();

	let mut Duplicate_Registrations:Vec<Duplicate_Registration> = Vec::new();

	let mut Error_Counts:Vec<(String, usize)> = Vec::new();

	let mut Start:Option<Start> = None;

	let mut Eager_Activated = false;

	let mut Error_Line_Count = 0usize;

	let mut Index = 0usize;

	while Index < Lines.len() {
		let Line = Lines[Index];

		if let Some(Parsed) = Parse_Start(Line) {
			Start = Some(Parsed);

			Index += 1;

			continue;
		}

		if Line.contains("[info] Eager extensions activated") {
			Eager_Activated = true;

			Index += 1;

			continue;
		}

		if let Some(Parsed) = Parse_Activation(Line) {
			if !Activation_IDs.contains(&Parsed.Extension) {
				Activation_IDs.push(Parsed.Extension.clone());
			}

			Activation_Events.push(Parsed);

			Index += 1;

			continue;
		}

		if let Some((Timestamp, Extension)) = Parse_Failure(Line) {
			let mut Detail_Lines:Vec<&str> = Vec::new();

			let mut Next = Index + 1;

			while Next < Lines.len() && Next < Index + 24 {
				let Candidate = Lines[Next];

				if Starts_Log_Line(Candidate) {
					break;
				}

				if Candidate.trim().is_empty() && !Detail_Lines.is_empty() {
					break;
				}

				Detail_Lines.push(Candidate);

				Next += 1;
			}

			let mut Detail = Line.to_string();

			for Entry in &Detail_Lines {
				Detail.push('\n');

				Detail.push_str(Entry);
			}

			let Message = Detail_Lines
				.iter()
				.find(|Entry| !Entry.trim().is_empty())
				.map(|Entry| Truncate(&Strip_Prefix(Entry), 500))
				.unwrap_or_default();

			Failed_Activations.push(Failed_Activation {
				Timestamp,

				Extension,

				Message,

				Proposal:Extract_Proposal(&Detail),

				Declares:Extract_Declares(&Detail),
			});

			Index += Detail_Lines.len() + 1;

			continue;
		}

		if let Some(Timestamp) = Timestamp_Prefix(Line) {
			let Rest = &Line[Timestamp.len()..];

			if let Some(After_Error) = Rest.strip_prefix(" [error] ") {
				if After_Error.contains("provider FAILED") {
					let Entry = Provider_Failure {
						Timestamp:Timestamp.to_string(),

						Text:Truncate(After_Error, 400),

						Next_Line:Truncate(
							&Strip_Prefix(
								Lines.get(Index + 1).copied().unwrap_or(""),
							),

							400,
						),
					};

					if Mentions_Git(&Entry.Text) {
						Git_Provider_Failures.push(Entry.clone());
					} else {
						Other_Provider_Failures.push(Entry.clone());
					}

					Provider_Failures.push(Entry);

					Index += 1;

					continue;
				}
			}
		}

		if let Some((Timestamp, Extension)) = Parse_Duplicate(Line) {
			Duplicate_Registrations.push(Duplicate_Registration {
				Timestamp,

				Extension,

				Text:Truncate(&Strip_Prefix(Line), 400),
			});

			Index += 1;

			continue;
		}

		if let Some((Extension, Proposal)) = Parse_Proposal_Violation(Line) {
			let Key = format!("{Extension}|{Proposal}");

			if !Proposal_Keys.contains(&Key) {
				Proposal_Keys.push(Key);

				Proposal_Violations.push(Proposal_Violation {
					Extension,

					Proposal,

					Timestamp:Timestamp_Prefix(Line).map(str::to_string),
				});
			}

			Index += 1;

			continue;
		}

		if let Some(Timestamp) = Timestamp_Prefix(Line) {
			let Rest = &Line[Timestamp.len()..];

			if let Some(Message) = Rest.strip_prefix(" [error] ") {
				if !Message.is_empty() {
					let Message = Truncate(Message, 500);

					if let Some(Entry) =
						Error_Counts.iter_mut().find(|Entry| Entry.0 == Message)

					{
						Entry.1 += 1;
					} else {
						Error_Counts.push((Message, 1));
					}

					Error_Line_Count += 1;
				}
			}
		}

		Index += 1;
	}

	let Error_Lines:Vec<Error_Line> = Error_Counts
		.iter()
		.map(|(Text, Count)| Error_Line { Text:Text.clone(), Count:*Count })
		.collect();

	let Total_Error_Line_Count = Error_Line_Count + Provider_Failures.len();

	let Git_Error_Line_Count = Provider_Failures
		.iter()
		.filter(|Entry| Mentions_Git(&Entry.Text))
		.count()

		+ Error_Lines
			.iter()
			.filter(|Entry| Mentions_Git(&Entry.Text))
			.map(|Entry| Entry.Count)
			.sum::<usize>();

	let Prettier_Error_Line_Count = Error_Lines
		.iter()
		.filter(|Entry| Mentions_Prettier(&Entry.Text))
		.map(|Entry| Entry.Count)
		.sum::<usize>();

	Segment {
		Found:true,

		Start,

		Line_Count:Lines.len(),

		Segment_Start_Line:Some(Start_Index + 1),

		Eager_Activated,

		Activation_Events:Activation_Events.into_iter().take(200).collect(),

		Activation_Extension_IDs:Activation_IDs,

		Failed_Activations:Failed_Activations
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Proposal_Violations:Proposal_Violations
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Provider_Failures:Provider_Failures
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Git_Provider_Failures:Git_Provider_Failures
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Other_Provider_Failures:Other_Provider_Failures
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Duplicate_Registrations:Duplicate_Registrations
			.into_iter()
			.take(Maximum_Samples)
			.collect(),

		Error_Lines:Error_Lines.into_iter().take(Maximum_Samples).collect(),

		Error_Line_Count:Total_Error_Line_Count,

		Git_Error_Line_Count,

		Prettier_Error_Line_Count,
	}
}
