//! # Scenario::Log::Header: parse the `[land-run]` first-line header
//!
//! ## Contract
//!
//! - `Header`: `First_Line`, `Parent_PID`, `PID`, `Run_ID` and optional
//!   `Started_At` read from the first line of a run-scoped `exthost.log`.
//! - `Parse_Line(First_Line) -> Option<Header>`: requires the `[land-run]`
//!   marker followed by `runID=`, `pid=` and `parentPID=` tokens in that order;
//!   `startedAt=` is optional. The token after each key must be non-empty and
//!   the two process identifiers must be unsigned integers.
//! - `Parse_File(Path) -> Option<Header>`: reads at most the first 4096 bytes
//!   of the file and parses its first line, tolerating a missing file.
//! - `MUST` stay dependency-free (`std` only) so the parser can be tested from
//!   an extracted harness.
//!
//! ## Limits
//!
//! - Reads only the header line; the rest of the log belongs to `Segment`.

/// One parsed `[land-run]` header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
	/// The first line of the log.
	pub First_Line: String,

	/// Parent process identifier.
	pub Parent_PID: u32,

	/// Extension-host process identifier.
	pub PID: u32,

	/// Run identifier.
	pub Run_ID: String,

	/// Optional start timestamp token.
	pub Started_At: Option<String>,
}

/// Parses the first line of a run-scoped log.
pub fn Parse_Line(First_Line: &str) -> Option<Header> {
	let Marker = First_Line.find("[land-run]")?;

	let Rest = &First_Line[Marker + "[land-run]".len()..];

	let mut Tokens = Rest.split_whitespace();

	let mut Run_ID: Option<String> = None;

	let mut PID: Option<u32> = None;

	let mut Parent: Option<u32> = None;

	let mut Started_At: Option<String> = None;

	for Token in Tokens.by_ref() {
		if let Some(Value) = Token.strip_prefix("runID=") {
			if !Value.is_empty() {
				Run_ID = Some(Value.to_string());
			}
		} else if let Some(Value) = Token.strip_prefix("pid=") {
			PID = Value.parse::<u32>().ok();
		} else if let Some(Value) = Token.strip_prefix("parentPID=") {
			Parent = Value.parse::<u32>().ok();

			break;
		} else {
			return None;
		}
	}

	if Run_ID.is_none() || PID.is_none() || Parent.is_none() {
		return None;
	}

	if let Some(Token) = Tokens.next() {
		if let Some(Value) = Token.strip_prefix("startedAt=") {
			if !Value.is_empty() {
				Started_At = Some(Value.to_string());
			}
		}
	}

	Some(Header {
		First_Line: First_Line.to_string(),

		Parent_PID: Parent?,

		PID: PID?,

		Run_ID: Run_ID?,

		Started_At,
	})
}

/// Parses the first line of the file at `Path`.
pub fn Parse_File(Path: &Path) -> Option<Header> {
	let mut File = std::fs::File::open(Path).ok()?;

	let mut Buffer = vec![0u8; 4096];

	let Read = std::io::Read::read(&mut File, &mut Buffer).ok()?;

	let Text = String::from_utf8_lossy(&Buffer[..Read]);

	let First = Text.split('\n').next().unwrap_or("");

	let First = First.strip_suffix('\r').unwrap_or(First);

	Parse_Line(First)
}

/// Validates one Header row: First_Line is required.
pub fn Validate_Header(Body: &Header) -> Result<(), String> {
	if Body.First_Line.trim().is_empty() {
		return Err(String::from("ScenarioHeader: First_Line is required"));
	}

	Ok(())
}

// Canonical ScenarioHeader Container kind (`Body = Header`).
Carrier::Define_Container_Kind!(
	HeaderKind,
	"ScenarioHeader",
	Header,
	Columns = ["First_Line", "Parent_PID", "PID", "Run_ID", "Started_At"],
	Validate = Validate_Header
);

/// Canonical Container row for one Header.
pub type HeaderContainer = Carrier::Row<HeaderKind>;

impl Header {
	/// Wraps this Header row as one canonical Container row.
	pub fn As_Container(&self) -> HeaderContainer {
		HeaderContainer::From_Body(
			format!("ScenarioHeader:{}", self.First_Line),
			self.clone(),
		)
	}
}

use std::path::Path;
