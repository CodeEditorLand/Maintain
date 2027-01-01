//! # Scenario::Log::Slice: read the bytes appended to one log since an offset
//!
//! ## Contract
//!
//! - `Slice`: `Path`, `Exists`, `Rotated`, `Start_Offset`, `End_Offset`,
//!   `Bytes_Read`, `Text` and optional `Error`.
//! - `Read(Path, Start_Offset) -> Slice`: reads the bytes appended since
//!   `Start_Offset`. When the file is shorter than `Start_Offset` the file
//!   rotated: `Rotated` is true and the whole file is returned.
//! - When nothing was appended the result carries an empty text and equal
//!   offsets.
//! - An unreadable or missing file returns `Exists: false`, `Bytes_Read: 0` and
//!   the error text; it never panics.
//! - `MUST` stay dependency-free (`std` only) so the reader can be tested from
//!   an extracted harness.
//!
//! ## Limits
//!
//! - Decodes invalid UTF-8 lossily, matching the JavaScript UTF-8 string
//!   conversion.
//! - Reads the whole appended slice into memory; callers bound the offset.

/// One read of appended log bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slice {
	/// Log path.
	pub Path: String,

	/// Whether the path existed and was readable.
	pub Exists: bool,

	/// Whether the file shrank below the start offset (rotation).
	pub Rotated: bool,

	/// Offset the read started at.
	pub Start_Offset: u64,

	/// Offset the read ended at.
	pub End_Offset: u64,

	/// Number of bytes read.
	pub Bytes_Read: u64,

	/// Decoded text of the read slice.
	pub Text: String,

	/// Optional read error.
	pub Error: Option<String>,
}

/// Reads the bytes appended to `Path` since `Start_Offset`.
pub fn Read(Path: &Path, Start_Offset: u64) -> Slice {
	let Display = Path.display().to_string();

	let Metadata = match std::fs::metadata(Path) {
		Ok(Value) => Value,

		Err(Error) => {
			return Slice {
				Path: Display,

				Exists: Path.exists(),

				Rotated: false,

				Start_Offset,

				End_Offset: Start_Offset,

				Bytes_Read: 0,

				Text: String::new(),

				Error: Some(Error.to_string()),
			};
		},
	};

	let Size = Metadata.len();

	if Size < Start_Offset {
		return Slice {
			Path: Display,

			Exists: true,

			Rotated: true,

			Start_Offset,

			End_Offset: Size,

			Bytes_Read: Size,

			Text: String::from_utf8_lossy(
				&std::fs::read(Path).unwrap_or_default(),
			)
			.into_owned(),

			Error: None,
		};
	}

	let Bytes_To_Read = Size - Start_Offset;

	if Bytes_To_Read == 0 {
		return Slice {
			Path: Display,

			Exists: true,

			Rotated: false,

			Start_Offset,

			End_Offset: Size,

			Bytes_Read: 0,

			Text: String::new(),

			Error: None,
		};
	}

	let mut File = match std::fs::File::open(Path) {
		Ok(Value) => Value,

		Err(Error) => {
			return Slice {
				Path: Display,

				Exists: Path.exists(),

				Rotated: false,

				Start_Offset,

				End_Offset: Start_Offset,

				Bytes_Read: 0,

				Text: String::new(),

				Error: Some(Error.to_string()),
			};
		},
	};

	let mut Buffer = vec![0u8; Bytes_To_Read as usize];

	if let Err(Error) =
		std::io::Seek::seek(&mut File, std::io::SeekFrom::Start(Start_Offset))
	{
		return Slice {
			Path: Display,

			Exists: true,

			Rotated: false,

			Start_Offset,

			End_Offset: Start_Offset,

			Bytes_Read: 0,

			Text: String::new(),

			Error: Some(Error.to_string()),
		};
	}

	match std::io::Read::read_exact(&mut File, &mut Buffer) {
		Ok(()) => {},

		Err(Error) => {
			return Slice {
				Path: Display,

				Exists: true,

				Rotated: false,

				Start_Offset,

				End_Offset: Start_Offset,

				Bytes_Read: 0,

				Text: String::new(),

				Error: Some(Error.to_string()),
			};
		},
	}

	Slice {
		Path: Display,

		Exists: true,

		Rotated: false,

		Start_Offset,

		End_Offset: Size,

		Bytes_Read: Bytes_To_Read,

		Text: String::from_utf8_lossy(&Buffer).into_owned(),

		Error: None,
	}
}

/// Validates one Slice row: Path is required.
pub fn Validate_Slice(Body: &Slice) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("ScenarioSlice: Path is required"));
	}

	Ok(())
}

// Canonical ScenarioSlice Container kind (`Body = Slice`).
Carrier::Define_Container_Kind!(
	SliceKind,
	"ScenarioSlice",
	Slice,
	Columns = [
		"Path",
		"Exists",
		"Rotated",
		"Start_Offset",
		"End_Offset",
		"Bytes_Read",
		"Text",
		"Error"
	],
	Validate = Validate_Slice
);

/// Canonical Container row for one Slice.
pub type SliceContainer = Carrier::Row<SliceKind>;

impl Slice {
	/// Wraps this Slice row as one canonical Container row.
	pub fn As_Container(&self) -> SliceContainer {
		SliceContainer::From_Body(
			format!("ScenarioSlice:{}", self.Path),
			self.clone(),
		)
	}
}

use std::path::Path;
