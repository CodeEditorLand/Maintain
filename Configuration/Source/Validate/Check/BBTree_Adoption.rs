//! # Validate::Check::BBTree_Adoption: first-party collections use bbtree, not std maps
//!
//! ## Contract
//!
//! - First-party stateful and derived collections use the workspace-pinned
//!   `bbtree` crate: `bbtree::unsync::BBTreeMap` and
//!   `bbtree::unsync::BBTreeSet` replace std `BTreeMap`, `BTreeSet`, `HashMap`
//!   and `HashSet` wherever the key or element is ordered and no external
//!   contract requires the std type.
//! - Scanned scopes: every `.rs` file under `Substrate`, `Element` and
//!   `TelemetryStack`; workspace-excluded paths, `Generated`/`generated`,
//!   `Documentation`, build output, caches and vendored `Dependency` trees are
//!   skipped.
//! - The scanner masks line and nested block comments, normal and byte strings,
//!   raw strings, and char literals, then matches the four std collection type
//!   names as whole identifiers. String-only exceptions therefore stay allowed:
//!   external/upstream type-name mappings, `#[schemars(with = "...")]` schema
//!   annotations, validator token tables and doc prose.
//! - `Exceptions`: documented file-path exceptions for a deliberate non-fit std
//!   collection; each row carries the exact root-relative path and reason.
//!   Empty by default; adding a row requires justification (for example an
//!   external API that cannot take `bbtree`).
//! - Generated-code templates: string and raw-string literals in non-test
//!   first-party Rust source are scanned for injected std collection code
//!   (`std::collections::{BTreeMap, BTreeSet, HashMap, HashSet}`, or a
//!   collection name used as a type or constructor with `<` or `::`). A hit is
//!   an `Error` with check `no-generated-template-std-map`;
//!   `Template_Exceptions` holds justified non-template literals such as a
//!   `#[schemars(with = "...")]` schema annotation.
//! - Generated Rust outputs under `Element/**/Generated/**` and
//!   `.config/land/generated/**` are scanned with the same code scanner for std
//!   collection type names; a stale artifact is an `Error` with check
//!   `no-generated-std-map` telling the owner to regenerate from the
//!   bbtree-emitting template (or fix the template), never to hand-edit the
//!   artifact. `Generated_Exceptions` holds justified legacy artifact rows
//!   (empty: every generated artifact must emit bbtree maps).
//! - Any remaining occurrence is an `Error` naming `path:line` and the std
//!   collection; the fix is `bbtree::unsync::{BBTreeMap, BBTreeSet}`. There is
//!   no legacy ratchet: task-471 migrated the remaining Elements and the guard
//!   keeps the baseline at zero.
//! - `MUST` report every hit in sorted path and line order, not stop at the
//!   first.
//! - `MUST` be registered in `Registry::Validators::Fn` (name `bbtree-adoption`)
//!   and mapped by a `VerificationMatrix` row, so `Maintain Validate` and
//!   `Maintain Gate` both enforce it.
//! - Read-only: the policy is a typed Rust table, not a generated baseline, so
//!   no `--UpdateBaseline` path can silently ratchet new debt.
//!
//! ## Limits
//!
//! - Lexical scanner, not a Rust AST: macro expansions are not resolved, and a
//!   type alias or re-export of a std collection under another name is not
//!   traced.
//! - `std::collections::hash_map::DefaultHasher` and other non-collection
//!   helpers are not matched; only the four collection type names are.
//! - Rustdoc trees, vendored dependencies and workspace-excluded research
//!   assets (`Element/Water`) are not scanned; generator templates are scanned
//!   through their string/raw-string literals and generated Rust outputs are
//!   scanned as code, while test source (`Test`/`tests`/`TestHarness`/fixture
//!   directories) is skipped by the template scan.

/// One documented file-path exception to the bbtree collection rule.
#[derive(Debug, Clone, Copy)]
pub struct Exception {
	/// Root-relative file path.
	pub Path: &'static str,

	/// Why the std collection is required here.
	pub Reason: &'static str,
}

/// Documented file-path exceptions; empty: every remaining std map is a defect.
pub const Exceptions: &[Exception] = &[];

/// Documented string-literal exceptions for the generated-template scan.
pub const Template_Exceptions: &[Exception] = &[Exception {
	Path: "Element/Maintain/Configuration/Source/Policy/Registry.rs",

	Reason: "#[schemars(with = ...)] schema annotation for the BBTreeMap field; the std type is the JsonSchema schema spelling, not generated code.",
}];

/// Documented generated-artifact exceptions; empty: every generated Rust
/// artifact must emit bbtree maps.
pub const Generated_Exceptions: &[Exception] = &[];

/// The std collection type names rejected by this guard.
pub const Rejected: &[&str] = &["BTreeMap", "BTreeSet", "HashMap", "HashSet"];

/// Directory names never descended into by the source scan.
const Ignore_Directories: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
	".ruff_cache",
	".vitest-cache",
	"Documentation",
	"Generated",
	"generated",
];

/// Directory names never descended into by the generated-artifact walk
/// (keeps `Generated`/`generated` reachable).
const Generated_Ignore_Directories: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
	".ruff_cache",
	".vitest-cache",
	"Documentation",
];

/// Scanned workspace roots.
const Roots: &[&str] = &["Substrate", "Element", "TelemetryStack"];

/// One rejected std collection occurrence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
	/// 1-based line number.
	pub Line: usize,

	/// The matched std collection type name.
	pub Name: &'static str,
}

/// Report first-party std map/set occurrences.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("bbtree-adoption");

	let Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Files: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Prefix in Roots {
		for File in Walk(&Root.join(*Prefix), &Walk_Options) {
			Files.push((Relative_To(&Root, &File), File));
		}
	}

	Files.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Files.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Scanned: usize = 0;

	let mut Excepted: usize = 0;

	let mut Hits: Vec<(String, Hit)> = Vec::new();

	let mut Template_Hits: Vec<(String, Hit)> = Vec::new();

	for (Relative, File) in &Files {
		if Exceptions.iter().any(|Each| Each.Path == Relative.as_str()) {
			Excepted += 1;

			continue;
		}

		let Ok(Text) = Read_Text(File) else {
			continue;
		};

		Scanned += 1;

		for Each in Scan_Text(&Text) {
			Hits.push((Relative.clone(), Each));
		}

		if !Is_Test_Path(Relative)
			&& !Template_Exceptions
				.iter()
				.any(|Each| Each.Path == Relative.as_str())
		{
			for Each in Scan_Templates(&Text) {
				Template_Hits.push((Relative.clone(), Each));
			}
		}
	}

	if Hits.is_empty() {
		Out.Pass(
			"no-std-map-collection",

			&format!(
				"{Scanned} first-party Rust file(s) scanned; 0 std BTreeMap/BTreeSet/HashMap/HashSet occurrences ({Excepted} documented exception file(s))"
			),
		);
	} else {
		for (Relative, Each) in &Hits {
			let Replacement = match Each.Name {
				"BTreeMap" | "HashMap" => "BBTreeMap",

				_ => "BBTreeSet",
			};

			Out.Error(
				"no-std-map-collection",

				&format!(
					"{Relative}:{}: std `{}` in first-party code; use `bbtree::unsync::{Replacement}` instead (or add a justified Exception in Validate/Check/BBTree_Adoption.rs only when bbtree does not fit)",

					Each.Line,

					Each.Name
				),
			);
		}
	}

	let Generated_Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories: Generated_Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: None,
	};

	let mut Generated_Files: Vec<(String, std::path::PathBuf)> = Vec::new();

	for File in Walk(&Root.join("Element"), &Generated_Walk_Options) {
		let Relative = Relative_To(&Root, &File);

		if Is_Generated_Path(&Relative) {
			Generated_Files.push((Relative, File));
		}
	}

	if Root.join(".config/land/generated").is_dir() {
		for File in Walk(&Root.join(".config/land/generated"), &Walk_Options) {
			Generated_Files.push((Relative_To(&Root, &File), File));
		}
	}

	Generated_Files.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	Generated_Files.dedup_by(|Left, Right| Left.0 == Right.0);

	let mut Generated_Scanned: usize = 0;

	let mut Generated_Hits: Vec<(String, Hit)> = Vec::new();

	for (Relative, File) in &Generated_Files {
		if Generated_Exceptions
			.iter()
			.any(|Each| Each.Path == Relative.as_str())
		{
			continue;
		}

		let Ok(Text) = Read_Text(File) else {
			continue;
		};

		Generated_Scanned += 1;

		for Each in Scan_Text(&Text) {
			Generated_Hits.push((Relative.clone(), Each));
		}
	}

	if Generated_Hits.is_empty() {
		Out.Pass(
			"no-generated-std-map",

			&format!(
				"{Generated_Scanned} generated Rust artifact(s) scanned; 0 std BTreeMap/BTreeSet/HashMap/HashSet occurrences"
			),
		);
	} else {
		for (Relative, Each) in &Generated_Hits {
			let Replacement = match Each.Name {
				"BTreeMap" | "HashMap" => "BBTreeMap",

				_ => "BBTreeSet",
			};

			Out.Error(
				"no-generated-std-map",

				&format!(
					"{Relative}:{}: generated artifact contains std `{}`; regenerate it from its bbtree-emitting generator/template (or fix the generator template) instead of editing the artifact by hand; expected `bbtree::unsync::{Replacement}`",

					Each.Line,

					Each.Name
				),
			);
		}
	}

	if Template_Hits.is_empty() {
		Out.Pass(
			"no-generated-template-std-map",

			&format!(
				"{Scanned} first-party Rust file(s) scanned; 0 generated-template std BTreeMap/BTreeSet/HashMap/HashSet injections"
			),
		);
	} else {
		for (Relative, Each) in &Template_Hits {
			let Replacement = match Each.Name {
				"BTreeMap" | "HashMap" => "BBTreeMap",

				_ => "BBTreeSet",
			};

			Out.Error(
				"no-generated-template-std-map",

				&format!(
					"{Relative}:{}: generated template injects std `{}`; emit `bbtree::unsync::{Replacement}` instead (or add a justified Template_Exception in Validate/Check/BBTree_Adoption.rs only for a non-template literal)",

					Each.Line,

					Each.Name
				),
			);
		}
	}

	Out
}

/// Scan Rust source text for std collection type names outside comments and
/// literals, in source order.
pub fn Scan_Text(Text: &str) -> Vec<Hit> {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Hits: Vec<Hit> = Vec::new();

	let mut At: usize = 0;

	let mut Line: usize = 1;

	while At < Length {
		let Byte = Bytes[At];

		if Byte == b'\n' {
			Line += 1;

			At += 1;

			continue;
		}

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'/') {
			At += 2;

			while At < Length && Bytes[At] != b'\n' {
				At += 1;
			}

			continue;
		}

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'*') {
			At += 2;

			let mut Depth: usize = 1;

			while At < Length && Depth > 0 {
				if Bytes[At] == b'\n' {
					Line += 1;

					At += 1;
				} else if Bytes[At] == b'/' && Bytes.get(At + 1) == Some(&b'*')
				{
					Depth += 1;

					At += 2;
				} else if Bytes[At] == b'*' && Bytes.get(At + 1) == Some(&b'/')
				{
					Depth -= 1;

					At += 2;
				} else {
					At += 1;
				}
			}

			continue;
		}

		if let Some((Start, Hashes)) = Raw_String_Start(Bytes, At) {
			At = Skip_Raw_String(Bytes, Start, Hashes, &mut Line);

			continue;
		}

		if Byte == b'"' || (Byte == b'b' && Bytes.get(At + 1) == Some(&b'"')) {
			At = if Byte == b'b' { At + 2 } else { At + 1 };

			while At < Length {
				if Bytes[At] == b'\\' {
					if Bytes.get(At + 1) == Some(&b'\n') {
						Line += 1;
					}

					At += 2;

					continue;
				}

				if Bytes[At] == b'"' {
					At += 1;

					break;
				}

				if Bytes[At] == b'\n' {
					Line += 1;
				}

				At += 1;
			}

			continue;
		}

		if Byte == b'\'' || (Byte == b'b' && Bytes.get(At + 1) == Some(&b'\''))
		{
			let Start = if Byte == b'b' { At + 1 } else { At };

			if let Some(End) = Character_Literal_End(Bytes, Start) {
				for Index in Start..End {
					if Bytes[Index] == b'\n' {
						Line += 1;
					}
				}

				At = End;

				continue;
			}
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let Start = At;

			At += 1;

			while At < Length
				&& (Bytes[At].is_ascii_alphanumeric() || Bytes[At] == b'_')
			{
				At += 1;
			}

			let Identifier = &Text[Start..At];

			if let Some(Name) =
				Rejected.iter().find(|Each| **Each == Identifier)
			{
				Hits.push(Hit { Line, Name: *Name });
			}

			continue;
		}

		At += 1;
	}

	Hits
}

/// Opening position and hash count of a raw string starting at `At`, if any.
fn Raw_String_Start(Bytes: &[u8], At: usize) -> Option<(usize, usize)> {
	if At > 0 {
		let Previous = Bytes[At - 1];

		if Previous.is_ascii_alphanumeric() || Previous == b'_' {
			return None;
		}
	}

	let mut Index = At;

	if Bytes.get(Index) == Some(&b'b') {
		Index += 1;
	}

	if Bytes.get(Index) != Some(&b'r') {
		return None;
	}

	Index += 1;

	let mut Hashes: usize = 0;

	while Bytes.get(Index) == Some(&b'#') {
		Hashes += 1;

		Index += 1;
	}

	if Bytes.get(Index) != Some(&b'"') {
		return None;
	}

	Some((Index + 1, Hashes))
}

/// Skip a raw string body until its matching quote and hash suffix.
fn Skip_Raw_String(
	Bytes: &[u8],

	mut At: usize,

	Hashes: usize,

	Line: &mut usize,
) -> usize {
	while At < Bytes.len() {
		if Bytes[At] == b'"' {
			let mut Check = At + 1;

			let mut Count: usize = 0;

			while Count < Hashes && Bytes.get(Check) == Some(&b'#') {
				Count += 1;

				Check += 1;
			}

			if Count == Hashes {
				return Check;
			}
		}

		if Bytes[At] == b'\n' {
			*Line += 1;
		}

		At += 1;
	}

	At
}

/// End position after the closing quote of a char literal starting at `Quote`.
fn Character_Literal_End(Bytes: &[u8], Quote: usize) -> Option<usize> {
	if Bytes.get(Quote) != Some(&b'\'') {
		return None;
	}

	let mut At = Quote + 1;

	let First = *Bytes.get(At)?;

	if First == b'\n' || First == b'\'' {
		return None;
	}

	if First == b'\\' {
		At += 1;

		let Escape = *Bytes.get(At)?;

		match Escape {
			b'u' => {
				if Bytes.get(At + 1) != Some(&b'{') {
					return None;
				}

				At += 2;

				while At < Bytes.len() && Bytes[At] != b'}' {
					if !Bytes[At].is_ascii_hexdigit() && Bytes[At] != b'_' {
						return None;
					}

					At += 1;
				}

				if Bytes.get(At) != Some(&b'}') {
					return None;
				}

				At += 1;
			},

			b'x' => {
				At += 1;

				if !Bytes.get(At).is_some_and(|Each| Each.is_ascii_hexdigit()) {
					return None;
				}

				At += 1;

				if !Bytes.get(At).is_some_and(|Each| Each.is_ascii_hexdigit()) {
					return None;
				}

				At += 1;
			},

			_ => {
				At += 1;
			},
		}
	} else {
		At += 1;
	}

	if Bytes.get(At) == Some(&b'\'') { Some(At + 1) } else { None }
}

/// Whether a root-relative path is a generated Rust output.
fn Is_Generated_Path(Relative: &str) -> bool {
	Relative.starts_with(".config/land/generated/")
		|| Relative
			.split('/')
			.any(|Segment| Segment == "Generated" || Segment == "generated")
}

/// Whether a root-relative path is test or fixture source skipped by the
/// generated-template scan.
fn Is_Test_Path(Relative: &str) -> bool {
	Relative.split('/').any(|Segment| {
		matches!(
			Segment,
			"Test" | "tests" | "TestHarness" | "fixtures" | "Fixtures"
		)
	})
}

/// Scan string and raw-string literals for injected std collection code.
pub fn Scan_Templates(Text: &str) -> Vec<Hit> {
	let Bytes = Text.as_bytes();

	let Length = Bytes.len();

	let mut Hits: Vec<Hit> = Vec::new();

	let mut At: usize = 0;

	let mut Line: usize = 1;

	while At < Length {
		let Byte = Bytes[At];

		if Byte == b'\n' {
			Line += 1;

			At += 1;

			continue;
		}

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'/') {
			At += 2;

			while At < Length && Bytes[At] != b'\n' {
				At += 1;
			}

			continue;
		}

		if Byte == b'/' && Bytes.get(At + 1) == Some(&b'*') {
			At += 2;

			let mut Depth: usize = 1;

			while At < Length && Depth > 0 {
				if Bytes[At] == b'\n' {
					Line += 1;

					At += 1;
				} else if Bytes[At] == b'/' && Bytes.get(At + 1) == Some(&b'*')
				{
					Depth += 1;

					At += 2;
				} else if Bytes[At] == b'*' && Bytes.get(At + 1) == Some(&b'/')
				{
					Depth -= 1;

					At += 2;
				} else {
					At += 1;
				}
			}

			continue;
		}

		if let Some((Start, Hashes)) = Raw_String_Start(Bytes, At) {
			let Start_Line = Line;

			let mut End = Start;

			let mut Closed = false;

			while End < Length {
				if Bytes[End] == b'"' {
					let mut Check = End + 1;

					let mut Count: usize = 0;

					while Count < Hashes && Bytes.get(Check) == Some(&b'#') {
						Count += 1;

						Check += 1;
					}

					if Count == Hashes {
						Closed = true;

						let Content = &Text[Start..End];

						Template_Hits_In_Content(
							Content, Start_Line, &mut Hits,
						);

						Line += Content
							.bytes()
							.filter(|Each| *Each == b'\n')
							.count();

						At = Check;

						break;
					}
				}

				End += 1;
			}

			if !Closed {
				let Content = &Text[Start..Length];

				Template_Hits_In_Content(Content, Start_Line, &mut Hits);

				Line += Content.bytes().filter(|Each| *Each == b'\n').count();

				At = Length;
			}

			continue;
		}

		if Byte == b'"' || (Byte == b'b' && Bytes.get(At + 1) == Some(&b'"')) {
			let Start = if Byte == b'b' { At + 2 } else { At + 1 };

			let Start_Line = Line;

			let mut End = Start;

			while End < Length {
				if Bytes[End] == b'\\' {
					if Bytes.get(End + 1) == Some(&b'\n') {
						Line += 1;
					}

					End += 2;

					continue;
				}

				if Bytes[End] == b'"' {
					break;
				}

				if Bytes[End] == b'\n' {
					Line += 1;
				}

				End += 1;
			}

			let Stop = End.min(Length);

			Template_Hits_In_Content(&Text[Start..Stop], Start_Line, &mut Hits);

			At = if End < Length { End + 1 } else { Length };

			continue;
		}

		if Byte == b'\'' || (Byte == b'b' && Bytes.get(At + 1) == Some(&b'\''))
		{
			let Start = if Byte == b'b' { At + 1 } else { At };

			if let Some(End) = Character_Literal_End(Bytes, Start) {
				for Index in Start..End {
					if Bytes[Index] == b'\n' {
						Line += 1;
					}
				}

				At = End;

				continue;
			}
		}

		At += 1;
	}

	Hits
}

/// Collect injected std collection names inside one string literal body.
fn Template_Hits_In_Content(
	Content: &str,

	Start_Line: usize,

	Hits: &mut Vec<Hit>,
) {
	let Has_Collections = Content.contains("std::collections::");

	let Bytes = Content.as_bytes();

	let Length = Bytes.len();

	let mut At: usize = 0;

	while At < Length {
		let Byte = Bytes[At];

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let Start = At;

			At += 1;

			while At < Length
				&& (Bytes[At].is_ascii_alphanumeric() || Bytes[At] == b'_')
			{
				At += 1;
			}

			let Identifier = &Content[Start..At];

			let Some(Name) = Rejected.iter().find(|Each| **Each == Identifier)
			else {
				continue;
			};

			let mut Next = At;

			while Next < Length && Bytes[Next].is_ascii_whitespace() {
				Next += 1;
			}

			let Code_Like = Bytes.get(Next) == Some(&b'<')
				|| (Bytes.get(Next) == Some(&b':')
					&& Bytes.get(Next + 1) == Some(&b':'));

			if Has_Collections || Code_Like {
				let Line = Start_Line
					+ Content[..Start]
						.bytes()
						.filter(|Each| *Each == b'\n')
						.count();

				Hits.push(Hit { Line, Name: *Name });
			}

			continue;
		}

		At += 1;
	}
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};
