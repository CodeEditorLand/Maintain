//! # Validate::Check::Acronym_Naming: ratchet new non-canonical acronym words
//!
//! ## Contract
//!
//! - First-party identifiers, file stems and directory names MUST use canonical
//!   acronym casing: `JSON`, `HTTP`, `ID`/`IDs`, `URL`, `URI`, `API`, `DTO`,
//!   `SCM`, `NLS`, `DCE`, `PID`, `CWD`, `ACL`, `gRPC`, `OTel`, `VSCode`,
//!   `GitHub`, `WebSocket`, `OAuth`, `GraphQL` (and the rest of the registry
//!   baseline in
//!   `Substrate/Store/Source/Build/Emit/Command_Registry/Acronym.rs` plus the
//!   internal tokens listed below).
//! - Boundary rules mirror `Command_Registry::Acronym::Valid`: a mixed-case
//!   token matches at the end of an identifier or before `_`, `.`, an ASCII
//!   digit or an ASCII uppercase letter; a plural `s` is accepted only before a
//!   boundary; `Os` at the end is not matched after an uppercase letter.
//! - The baseline is a vocabulary, not a count: `Words` lists the legacy
//!   non-canonical identifier words already present when the ratchet was
//!   seeded. Legacy words stay allowed (reusing them is not new debt); a word
//!   that is not in the baseline is reported as a `Warning` with its canonical
//!   replacement and up to six sample locations.
//! - SCREAMING_SNAKE_CASE names (environment-variable style, including
//!   `OTEL_*`, `VSCODE_*`, `GITHUB_*` and `__LAND_*`) are preserved verbatim
//!   and never reported. Product names (`Rest`, `Vine`, `Tauri`, `Sky`, ...)
//!   are not acronyms and never match.
//! - Only identifiers outside comments and string literals are scanned, so
//!   upstream wire strings, documentation prose and test fixture text cannot
//!   create findings. Upstream-ported trees (`Element/Mountain/Configuration/
//!   Source/VSCode/**`), generated directories (`Generated`, `.config`), build
//!   output (`Target`, `dist`, `node_modules`), vendored code (`TestHarness`,
//!   `vendor`, `Dependency`) and docs are not scanned.
//! - Baseline update: `Maintain Validate --Only acronym-naming
//!   --UpdateBaseline` writes `Element/Maintain/Configuration/Validate/
//!   Baseline/acronym-naming.json`. The validator is read-only otherwise.
//! - `MUST` report every new word, not stop at the first (mechanism: one
//!   `BTreeMap` of words, then one report row per new word in sorted order).
//!
//! ## Limits
//!
//! - The scan is a lightweight lexer, not a full parser: identifiers inside
//!   TypeScript template-literal interpolations and JavaScript regular
//!   expression literals are skipped, and non-ASCII identifiers are ignored.
//! - Files larger than 4 MiB are skipped as generated or vendored.
//! - The baseline is vocabulary-based: once a legacy word is allowed, a new
//!   occurrence of that same legacy word is not counted as new debt. The
//!   validator never rewrites legacy debt; fixing a legacy word is progress and
//!   `--UpdateBaseline` locks the smaller vocabulary in.
//! - A brand-new external identifier whose acronym segment was never seen in
//!   the tree before is reported once as a warning; review its provenance and
//!   either rename the wrapper or refresh the baseline with evidence.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use crate::Validate::{
	Options,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		Read_JSON,
		Read_Text,
		Relative_To,
		Sample,
		Walk,
		Walk_Options,
		Write_JSON,
	},
};

/// Relative path of the naming ratchet baseline.
pub const Baseline_Relative:&str =
	"Element/Maintain/Configuration/Validate/Baseline/acronym-naming.json";

/// First-party roots scanned by the naming ratchet.
const Roots:&[&str] =
	&["Element", "Substrate", "Container", "Script", "Require"];

/// Source suffixes whose identifiers are scanned.
const Extensions:&[&str] = &[".rs", ".ts", ".tsx", ".js", ".mjs", ".cjs"];

/// Directories never descended into: build output, generated code, vendored
/// code, documentation and fixtures.
const Ignore_Dirs:&[&str] = &[
	"Target",

	"target",

	"node_modules",

	".git",

	"dist",

	"coverage",

	".turbo",

	".astro",

	"Documentation",

	"TestHarness",

	"vendor",

	"Dependency",

	"Generated",

	"generated",

	"fixtures",

	"doc",

	".vitest-cache",

	".ruff_cache",
];

/// Relative prefixes that hold upstream-ported code, not first-party names.
const Ignored_Prefixes:&[&str] =
	&["Element/Mountain/Configuration/Source/VSCode/"];

/// Maximum source file size scanned; larger files are generated or vendored.
const Max_Bytes:u64 = 4 * 1024 * 1024;

/// Acronym mappings and the boundary rule are owned by the canonical
/// `Store::Build::Emit::Command_Registry::Acronym` module; the validator
/// only scans identifiers and never keeps a second copy of the table.
pub use Store::Build::Emit::Command_Registry::Acronym::{

	All_Caps_Improper,

	Find_Improper,

	Internal_Mappings,

	Normalize,

	Registry_Mappings,

	Valid,
};

/// One scanned candidate word: its sample locations, bounded.
#[derive(Debug, Clone, Default)]
pub struct Counts {

	/// Number of source files scanned.
	pub Files_Scanned:usize,

	/// Candidate word to up to eight `file:line` samples.
	pub Words:BTreeMap<String, Vec<String>>,

	/// Total candidate occurrences (words may repeat).
	pub Occurrences:usize,
}

/// SCREAMING_SNAKE_CASE environment-variable style names are preserved.
fn Is_Environment_Style(Identifier:&str) -> bool {

	Identifier.contains('_')

		&& Identifier.bytes().all(|Byte| {
			Byte == b'_' || Byte.is_ascii_digit() || Byte.is_ascii_uppercase()
		})
}

fn Record(Word:&str, Location:&str, Counts:&mut Counts) {

	Counts.Occurrences += 1;

	let Samples = Counts.Words.entry(Word.to_string()).or_default();

	if Samples.len() < 8 {
		Samples.push(Location.to_string());
	}
}

/// Visit every identifier outside comments and string literals; shared with
/// the dependency-graph validator so both use the same source lexer.
pub(crate) fn Visit_Identifiers(
	Text:&str,

	Script:bool,

	On:&mut dyn FnMut(&str, usize),
) {

	let Bytes = Text.as_bytes();

	let Len = Bytes.len();

	let mut Index = 0usize;

	let mut Line = 1usize;

	while Index < Len {
		let Byte = Bytes[Index];

		if Byte == b'\n' {
			Line += 1;

			Index += 1;

			continue;
		}

		if Byte == b'/' && Index + 1 < Len {
			let Next = Bytes[Index + 1];

			if Next == b'/' {
				Index += 2;

				while Index < Len && Bytes[Index] != b'\n' {
					Index += 1;
				}

				continue;
			}

			if Next == b'*' {
				Index += 2;

				let mut Depth = 1usize;

				while Index < Len && Depth > 0 {
					if Bytes[Index] == b'\n' {
						Line += 1;

						Index += 1;
					} else if Bytes[Index] == b'/'
						&& Index + 1 < Len
						&& Bytes[Index + 1] == b'*'
						&& !Script
					{
						Depth += 1;

						Index += 2;
					} else if Bytes[Index] == b'*'
						&& Index + 1 < Len
						&& Bytes[Index + 1] == b'/'
					{
						Depth -= 1;

						Index += 2;
					} else {
						Index += 1;
					}
				}

				continue;
			}
		}

		if Byte == b'"' {
			Index += 1;

			while Index < Len {
				if Bytes[Index] == b'\\' {
					Index += 2;

					continue;
				}

				if Bytes[Index] == b'\n' {
					Line += 1;
				}

				if Bytes[Index] == b'"' {
					Index += 1;

					break;
				}

				Index += 1;
			}

			continue;
		}

		if Script && (Byte == b'\'' || Byte == b'`') {
			let Quote = Byte;

			Index += 1;

			while Index < Len {
				if Bytes[Index] == b'\\' {
					Index += 2;

					continue;
				}

				if Bytes[Index] == b'\n' {
					Line += 1;
				}

				if Bytes[Index] == Quote {
					Index += 1;

					break;
				}

				Index += 1;
			}

			continue;
		}

		if !Script && Byte == b'\'' {
			if Index + 1 < Len {
				let Next = Bytes[Index + 1];

				if Next == b'\\' {
					let mut Cursor = Index + 2;

					while Cursor < Len && Cursor < Index + 12 {
						if Bytes[Cursor] == b'\'' {
							Cursor += 1;

							break;
						}

						if Bytes[Cursor] == b'\n' {
							break;
						}

						Cursor += 1;
					}

					Index = Cursor;

					continue;
				}

				if Index + 2 < Len && Bytes[Index + 2] == b'\'' && Next != b'\n'
				{
					Index += 3;

					continue;
				}
			}

			Index += 1;

			continue;
		}

		if !Script && Byte == b'r' {
			let mut Cursor = Index + 1;

			let mut Hashes = 0usize;

			while Cursor < Len && Bytes[Cursor] == b'#' {
				Hashes += 1;

				Cursor += 1;
			}

			if Cursor < Len && Bytes[Cursor] == b'"' {
				Cursor += 1;

				while Cursor < Len {
					if Bytes[Cursor] == b'\n' {
						Line += 1;
					}

					if Bytes[Cursor] == b'"' {
						let mut Closing = 0usize;

						let mut Probe = Cursor + 1;

						while Probe < Len
							&& Closing < Hashes
							&& Bytes[Probe] == b'#'
						{
							Closing += 1;

							Probe += 1;
						}

						if Closing == Hashes {
							Cursor = Probe;

							break;
						}
					}

					Cursor += 1;
				}

				Index = Cursor;

				continue;
			}
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let Start = Index;

			while Index < Len
				&& (Bytes[Index].is_ascii_alphanumeric()
					|| Bytes[Index] == b'_')

			{
				Index += 1;
			}

			let Identifier = &Text[Start..Index];

			if !Is_Environment_Style(Identifier) {
				On(Identifier, Line);
			}

			continue;
		}

		Index += 1;
	}
}

/// Scan one source file's identifiers and record non-canonical words.
pub fn Scan_Text(Relative:&str, Text:&str, Counts:&mut Counts) {

	let Script = !Relative.ends_with(".rs");

	Visit_Identifiers(Text, Script, &mut |Identifier, Line| {
		if Find_Improper(Identifier).is_some() {
			Record(Identifier, &format!("{Relative}:{Line}"), Counts);
		}
	});
}

/// Scan every path component (directories and the file stem).
fn Scan_Path(Relative:&str, Counts:&mut Counts) {

	let Components:Vec<&str> = Relative.split('/').collect();

	for (Position, Component) in Components.iter().enumerate() {
		let Last = Position + 1 == Components.len();

		let Stem = match Last {
			true => {
				Component
					.rsplit_once('.')
					.map(|(Stem, _)| Stem)
					.unwrap_or(Component)
			},

			false => *Component,
		};

		if Stem.is_empty() || Stem == "." || Stem == ".." {
			continue;
		}

		if Find_Improper(Stem).is_some() {
			Record(Stem, Relative, Counts);
		}
	}
}

/// Scan every first-party source under `Root`.
pub fn Scan(Root:&Path) -> Counts {

	let mut Counts = Counts::default();

	let Walk_Options = Walk_Options {
		Extensions:Some(Extensions),

		Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:Some(Max_Bytes),
	};

	for Directory in Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Walk_Options) {
			let Relative = Relative_To(Root, &File);

			if Ignored_Prefixes
				.iter()
				.any(|Prefix| Relative.starts_with(Prefix))

			{
				continue;
			}

			Counts.Files_Scanned += 1;

			Scan_Path(&Relative, &mut Counts);

			if let Ok(Text) = Read_Text(&File) {
				Scan_Text(&Relative, &Text, &mut Counts);
			}
		}
	}

	Counts
}

/// Run the acronym naming ratchet; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("acronym-naming");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Counts = Scan(&Root);

	Report.Info(
		"naming scan",

		&format!(
			"{} source file(s) scanned; {} distinct candidate word(s), {} occurrence(s)",

			Counts.Files_Scanned,

			Counts.Words.len(),

			Counts.Occurrences
		),
	);

	if Options.Update_Baseline {
		let Words:Vec<&String> = Counts.Words.keys().collect();

		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only acronym-naming --UpdateBaseline",
			"Note": "Legacy non-canonical acronym words allowed by the naming ratchet. New words are reported as warnings; fix the producer instead of adding a word here unless its provenance is external or upstream.",
			"Schema": 1,
			"Words": Words,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info("baseline updated", Baseline_Relative),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	let mut Allowed:Option<BTreeSet<String>> = None;

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				let Words = Value
					.get("Words")
					.and_then(serde_json::Value::as_array)
					.map(|Rows| {
						Rows.iter()
							.filter_map(|Row| Row.as_str().map(str::to_string))
							.collect::<BTreeSet<String>>()
					});

				match Words {
					Some(Words) => Allowed = Some(Words),

					None => {
						Report.Error(
							"parse ratchet baseline",

							&format!(
								"{Baseline_Relative} has no `Words` array"
							),
						)
					},
				}
			},

			Err(Error) => Report.Error("parse ratchet baseline", &Error),
		}
	} else {
		Report.Error(
			"ratchet baseline",

			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only acronym-naming --UpdateBaseline`"
			),
		);
	}

	let Some(Allowed) = Allowed else {
		return Report;
	};

	let mut New_Words:Vec<String> = Vec::new();

	let mut Legacy_Present = 0usize;

	for (Word, Samples) in &Counts.Words {
		if Allowed.contains(Word) {
			Legacy_Present += 1;

			continue;
		}

		New_Words.push(Word.clone());

		Report.Warn(
			&format!("new acronym debt: {Word}"),

			&format!(
				"use `{}`; samples: {}",

				Normalize(Word),

				Sample(Samples, 6)
			),
		);
	}

	if New_Words.is_empty() {
		Report.Pass(
			"no new acronym debt",

			&format!(
				"{Legacy_Present} legacy candidate word(s) remain allowed by the baseline"
			),
		);
	} else {
		Report.Info(
			"new acronym debt",

			&format!(
				"{} word(s) absent from the baseline; rename the producer or review external/upstream provenance",

				New_Words.len()
			),
		);
	}

	Report
}
