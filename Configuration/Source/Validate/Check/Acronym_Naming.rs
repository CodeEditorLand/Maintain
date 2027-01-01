//! # Validate::Check::Acronym_Naming: ratchet non-canonical acronym, abbreviation and action names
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
//! - First-party identifiers, file stems and directory names MUST use full
//!   words instead of abbreviations: `Environment`, `Configuration`,
//!   `Argument`, `Command`, `Directory`, `Package`, `Repository`, `Source`,
//!   `Destination`, `Message`, `Request`, `Response`, `Error` and `Function`.
//!   `Abbreviation_Mappings` owns the boundary-aware replacement table,
//!   including plural forms (`Dirs` -> `Directories`, `Repos` ->
//!   `Repositories`). A token matches when it ends at the end of the identifier
//!   or before `_`, `.`, an ASCII digit or an ASCII uppercase letter, so
//!   `Config` matches `BuildConfig` but never `Configuration`.
//! - New first-party actions MUST use present-tense action verbs instead of
//!   past participles, gerunds or agent nouns: `Parse`, `Validate`, `Render`,
//!   `Resolve`, `Build`, `Read`, `Write`, `Collect`, `Normalize`, `Convert`.
//!   `Action_Mappings` owns the boundary-aware replacement table
//!   (`Parser`/`Parsing`/`Parsed` -> `Parse`, `Validator`/`Validation`/
//!   `Validated` -> `Validate`, `Renderer`/`Rendering`/`Rendered` -> `Render`,
//!   and the matching rows for Resolve, Build, Read, Write, Collect, Normalize
//!   and Convert).
//! - Boundary rules for acronyms mirror `Command_Registry::Acronym::Valid`: a
//!   mixed-case token matches at the end of an identifier or before `_`, `.`,
//!   an ASCII digit or an ASCII uppercase letter; a plural `s` is accepted only
//!   before a boundary; `Os` at the end is not matched after an uppercase
//!   letter. Full-word and action tokens use the same end boundary.
//! - Language and standard-library identifiers whose spelling is external
//!   (`Err`, `Fn`, `FnMut`, `FnOnce`) are preserved and never reported;
//!   SCREAMING_SNAKE_CASE names (environment-variable style, including
//!   `OTEL_*`, `VSCODE_*`, `GITHUB_*` and `__LAND_*`) are preserved verbatim.
//!   Product names (`Rest`, `Vine`, `Tauri`, `Sky`, ...) are not acronyms and
//!   never match.
//! - Observability wire identifiers are preserved by construction rather than
//!   by baseline entries: telemetry event ids and OTel/1DS names are string
//!   literals (never scanned), and renderer-injected `__LAND_GRPC_*` globals
//!   are SCREAMING_SNAKE_CASE `__LAND_*` names skipped by
//!   `Is_Environment_Style`. Their generated Rust/TS variant identifiers and
//!   property constants are scanned and must follow this standard.
//! - Generator-emitted names are covered: `Generated`/`generated` output
//!   directories are scanned by a second pass with the same lexer and rules,
//!   recorded in their own baseline families so upstream-generated legacy names
//!   stay explicit and new generator output cannot introduce non-canonical
//!   first-party names.
//! - Only identifiers outside comments and string literals are scanned, so
//!   upstream wire strings, documentation prose and test fixture text cannot
//!   create findings. Upstream-ported trees (`Element/Mountain/Configuration/
//!   Source/VSCode/**`), generated rustdoc (`Documentation`), build output
//!   (`Target`, `dist`, `node_modules`), vendored code (`TestHarness`,
//!   `vendor`, `Dependency`) and fixtures are not scanned.
//! - First-party Rust source MUST NOT contain a `:::` token outside comments,
//!   string, char and raw-string literals: `rustfmt.toml`'s `space_after_colon
//!   = false` collapses `Field: ::Crate::Path` into invalid
//!   `Field:::Crate::Path`. Every hit is an `Error` naming its `file:line`; it
//!   is never ratcheted.
//! - The baseline is an explicit **removal-only** vocabulary (Schema 2):
//!   `Words` (acronym casing), `Abbreviations` (full words), `Action_Names`
//!   (present-tense action verbs), and `Generated_Words`,
//!   `Generated_Abbreviations`, `Generated_Action_Names` for generator output.
//!   Legacy entries stay allowed; a finding absent from its baseline family is
//!   reported as a `Warning` with its suggested replacement and up to six
//!   sample locations. `--UpdateBaseline` only removes entries that no longer
//!   occur; it never adds a new finding. New debt MUST be renamed, or its
//!   external/upstream provenance documented in this module and the vocabulary
//!   reviewed explicitly.
//! - Baseline update: `Maintain Validate --Only acronym-naming
//!   --UpdateBaseline` writes `Element/Maintain/Configuration/Validate/
//!   Baseline/acronym-naming.json`. The validator is read-only otherwise.
//! - `MUST` report every new finding, not stop at the first (mechanism: one
//!   `BBTreeMap` per family, then one report row per new word in sorted order).
//!
//! ## Limits
//!
//! - The scan is a lightweight lexer, not a full parser: identifiers inside
//!   TypeScript template-literal interpolations and JavaScript regular
//!   expression literals are skipped, and non-ASCII identifiers are ignored.
//! - Lowercase words and lowercase snake_case segments (`config_path`,
//!   `read_dir`, `std::env`) are not matched: they overlap language and library
//!   names such as `map_err` and `read_dir`. New lowercase first-party
//!   identifiers remain governed by review.
//! - Singular-form coverage is mechanical for abbreviated plurals (`Dirs` ->
//!   `Directories`, `Args` -> `Arguments`); generic plural nouns that the
//!   domain requires (table rows, collections) are not flagged. Action-verb
//!   coverage is the explicit `Action_Mappings` family, not a general English
//!   verb classifier.
//! - Files larger than 4 MiB are skipped as generated or vendored.
//! - The `:::` guard is lexical, not a Rust parser: it runs on the shared
//!   source lexer, skips comments and string/char/raw-string literals, and
//!   regex literals in Rust source are raw strings so `(?:::Fn)` is allowed.
//! - The baseline is vocabulary-based: once a legacy identifier is allowed, a
//!   new occurrence of that same legacy identifier is not counted as new debt.
//!   The validator never rewrites legacy debt; fixing a legacy identifier is
//!   progress and `--UpdateBaseline` locks the smaller vocabulary in.
//! - A brand-new external identifier whose token was never seen in the tree
//!   before is reported once as a warning; review its provenance and either
//!   rename the wrapper or document it explicitly.

use std::path::Path;

use ::ValidateModel::{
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
	&["Element", "Substrate", "TelemetryStack", "Script", "Require"];

/// Source suffixes whose identifiers are scanned.
const Extensions:&[&str] = &[".rs", ".ts", ".tsx", ".js", ".mjs", ".cjs"];

/// Directories never descended into for source scans: build output, generated
/// code, vendored code, documentation and fixtures.
const Ignore_Directories:&[&str] = &[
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

/// Directory names never descended into for generator-output scans: the same
/// list as `Ignore_Directories` except `Generated`/`generated`, so emitted
/// projections are scanned by the second pass.
const Generated_Ignore_Directories:&[&str] = &[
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
use bbtree::unsync::{BBTreeMap, BBTreeSet};

pub use Store::Build::Emit::Command_Registry::Acronym::{

	All_Caps_Improper,

	Find_Improper,

	Internal_Mappings,

	Normalize,

	Registry_Mappings,

	Valid,
};

/// Full-word replacements for abbreviated first-party identifier tokens. The
/// table is boundary-aware: `Config` matches `BuildConfig` but not
/// `Configuration`, and plurals are explicit so `Dirs` suggests
/// `Directories` rather than `Directorys`.
pub const Abbreviation_Mappings:&[(&str, &str)] = &[
	("Env", "Environment"),

	("Envs", "Environments"),

	("Config", "Configuration"),

	("Configs", "Configurations"),

	("Arg", "Argument"),

	("Args", "Arguments"),

	("Cmd", "Command"),

	("Cmds", "Commands"),

	("Dir", "Directory"),

	("Dirs", "Directories"),

	("Pkg", "Package"),

	("Pkgs", "Packages"),

	("Repo", "Repository"),

	("Repos", "Repositories"),

	("Src", "Source"),

	("Srcs", "Sources"),

	("Dest", "Destination"),

	("Dests", "Destinations"),

	("Msg", "Message"),

	("Msgs", "Messages"),

	("Req", "Request"),

	("Reqs", "Requests"),

	("Resp", "Response"),

	("Resps", "Responses"),

	("Err", "Error"),

	("Errs", "Errors"),

	("Fn", "Function"),

	("Fns", "Functions"),
];

/// Present-tense action replacements for past-participle, gerund and
/// agent-noun first-party identifier tokens.
pub const Action_Mappings:&[(&str, &str)] = &[
	("Parser", "Parse"),

	("Parsing", "Parse"),

	("Parsed", "Parse"),

	("Validator", "Validate"),

	("Validation", "Validate"),

	("Validated", "Validate"),

	("Renderer", "Render"),

	("Rendering", "Render"),

	("Rendered", "Render"),

	("Resolver", "Resolve"),

	("Resolving", "Resolve"),

	("Resolved", "Resolve"),

	("Builder", "Build"),

	("Building", "Build"),

	("Built", "Build"),

	("Reader", "Read"),

	("Reading", "Read"),

	("Writer", "Write"),

	("Writing", "Write"),

	("Collector", "Collect"),

	("Collecting", "Collect"),

	("Collected", "Collect"),

	("Normalizer", "Normalize"),

	("Normalizing", "Normalize"),

	("Normalized", "Normalize"),

	("Converter", "Convert"),

	("Converting", "Convert"),

	("Converted", "Convert"),
];

/// Language and standard-library identifiers whose abbreviated spelling is an
/// external contract and never first-party naming debt.
const Language_Identifiers:&[&str] = &["Err", "Fn", "FnMut", "FnOnce"];

/// One scanned candidate word: its sample locations, bounded.
#[derive(Debug, Clone, Default)]
pub struct Counts {

	/// Number of source files scanned.
	pub Files_Scanned:usize,

	/// Number of generated files scanned.
	pub Generated_Files_Scanned:usize,

	/// Candidate acronym word to up to eight `file:line` samples.
	pub Words:BBTreeMap<String, Vec<String>>,

	/// Candidate abbreviated identifier to up to eight samples.
	pub Abbreviations:BBTreeMap<String, Vec<String>>,

	/// Candidate action-noun/gerund/past-participle identifier to samples.
	pub Action_Names:BBTreeMap<String, Vec<String>>,

	/// Generated-output acronym candidates.
	pub Generated_Words:BBTreeMap<String, Vec<String>>,

	/// Generated-output abbreviation candidates.
	pub Generated_Abbreviations:BBTreeMap<String, Vec<String>>,

	/// Generated-output action-name candidates.
	pub Generated_Action_Names:BBTreeMap<String, Vec<String>>,

	/// Total acronym candidate occurrences (words may repeat).
	pub Occurrences:usize,

	/// Rust source sites carrying a `:::` token outside comments and literals,
	/// keyed by repository-relative path with `file:line` samples.
	pub Corrupted_Paths:BBTreeMap<String, Vec<String>>,
}

/// One baseline vocabulary, read from the Schema 2 baseline document.
#[derive(Debug, Clone, Default)]
struct Baseline_Sets {

	Words:BBTreeSet<String>,

	Abbreviations:BBTreeSet<String>,

	Action_Names:BBTreeSet<String>,

	Generated_Words:BBTreeSet<String>,

	Generated_Abbreviations:BBTreeSet<String>,

	Generated_Action_Names:BBTreeSet<String>,
}

/// SCREAMING_SNAKE_CASE environment-variable style names are preserved.
fn Is_Environment_Style(Identifier:&str) -> bool {

	Identifier.contains('_')

		&& Identifier.bytes().all(|Byte| {
			Byte == b'_' || Byte.is_ascii_digit() || Byte.is_ascii_uppercase()
		})
}

/// Whether an identifier is a preserved language or standard-library name.
fn Is_Preserved_Identifier(Identifier:&str) -> bool {

	Language_Identifiers.iter().any(|Each| *Each == Identifier)
}

/// Whether a full-word or action token ends at an identifier boundary.
fn Token_Boundary(Bytes:&[u8], End:usize) -> bool {

	if End == Bytes.len() {
		return true;
	}

	let Character = Bytes[End];

	Character == b'_'
		|| Character == b'.'
		|| Character.is_ascii_digit()

		|| Character.is_ascii_uppercase()
}

/// The first abbreviated token in `Identifier` with its full-word replacement.
pub fn Find_Abbreviation(
	Identifier:&str,
) -> Option<(&'static str, &'static str)> {

	if Is_Preserved_Identifier(Identifier) {
		return None;
	}

	let Bytes = Identifier.as_bytes();

	for (Old, New) in Abbreviation_Mappings {
		let Old_Bytes = Old.as_bytes();

		let mut Index = 0usize;

		while Index + Old_Bytes.len() <= Bytes.len() {
			if Bytes[Index..].starts_with(Old_Bytes)

				&& Token_Boundary(Bytes, Index + Old_Bytes.len())

			{
				return Some((*Old, *New));
			}

			Index += 1;
		}
	}

	None
}

/// The first action-noun, gerund or past-participle token in `Identifier`
/// with its present-tense replacement.
pub fn Find_Action(Identifier:&str) -> Option<(&'static str, &'static str)> {

	if Is_Preserved_Identifier(Identifier) {
		return None;
	}

	let Bytes = Identifier.as_bytes();

	for (Old, New) in Action_Mappings {
		let Old_Bytes = Old.as_bytes();

		let mut Index = 0usize;

		while Index + Old_Bytes.len() <= Bytes.len() {
			if Bytes[Index..].starts_with(Old_Bytes)

				&& Token_Boundary(Bytes, Index + Old_Bytes.len())

			{
				return Some((*Old, *New));
			}

			Index += 1;
		}
	}

	None
}

/// Replace every boundary-valid occurrence of `Old` with `New`.
fn Replace_Token(Name:&str, Old:&str, New:&str) -> String {

	if !Name.contains(Old) {
		return Name.to_string();
	}

	let Bytes = Name.as_bytes();

	let Old_Bytes = Old.as_bytes();

	let mut Out = String::with_capacity(Name.len());

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if Bytes[Index..].starts_with(Old_Bytes) {
			let End = Index + Old_Bytes.len();

			if Token_Boundary(Bytes, End) {
				Out.push_str(New);

				Index = End;

				continue;
			}
		}

		let Some((Character, Width)) = Hosted::Text::Next_Char::Fn(Name, Index)

		else {
			break;
		};

		Out.push(Character);

		Index += Width;
	}

	Out
}

/// Normalize every abbreviated token in `Identifier` until stable.
pub fn Normalize_Abbreviation(Identifier:&str) -> String {

	if Is_Preserved_Identifier(Identifier) {
		return Identifier.to_string();
	}

	let mut Current = Identifier.to_string();

	for _ in 0..8 {
		let mut Next = Current.clone();

		for (Old, New) in Abbreviation_Mappings {
			Next = Replace_Token(&Next, Old, New);
		}

		if Next == Current {
			break;
		}

		Current = Next;
	}

	Current
}

/// Normalize every action token in `Identifier` until stable.
pub fn Normalize_Action(Identifier:&str) -> String {

	if Is_Preserved_Identifier(Identifier) {
		return Identifier.to_string();
	}

	let mut Current = Identifier.to_string();

	for _ in 0..8 {
		let mut Next = Current.clone();

		for (Old, New) in Action_Mappings {
			Next = Replace_Token(&Next, Old, New);
		}

		if Next == Current {
			break;
		}

		Current = Next;
	}

	Current
}

fn Record(Map:&mut BBTreeMap<String, Vec<String>>, Word:&str, Location:&str) {

	let Samples = Map.entry(Word.to_string()).or_default();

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

	Walk_Source(Text, Script, On, &mut |_| {});
}

/// Walk Rust/TypeScript source bytes outside comments, strings, char and
/// raw-string literals; report identifiers and Rust `:::` tokens with lines.
fn Walk_Source(
	Text:&str,

	Script:bool,

	On_Identifier:&mut dyn FnMut(&str, usize),

	On_Triple_Colon:&mut dyn FnMut(usize),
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
			Index += 1;

			while Index < Len {
				if Bytes[Index] == b'\\' {
					Index += 2;

					continue;
				}

				if Bytes[Index] == b'\n' {
					Line += 1;
				}

				if Bytes[Index] == Byte {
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
				On_Identifier(Identifier, Line);
			}

			continue;
		}

		if !Script
			&& Byte == b':'
			&& Index + 2 < Len
			&& Bytes[Index + 1] == b':'
			&& Bytes[Index + 2] == b':'
		{
			On_Triple_Colon(Line);

			Index += 3;

			while Index < Len && Bytes[Index] == b':' {
				Index += 1;
			}

			continue;
		}

		Index += 1;
	}
}

/// Scan one source text's identifiers into the matching source or generated
/// candidate families.
fn Scan_Text_With(
	Relative:&str,

	Text:&str,

	Generated:bool,

	Counts:&mut Counts,
) {

	let Rust = Relative.ends_with(".rs");

	let mut Triple_Colons:Vec<usize> = Vec::new();

	Walk_Source(
		Text,

		!Rust,

		&mut |Identifier, Line| {
			let Improper = Find_Improper(Identifier).is_some();

			let Abbreviated = Find_Abbreviation(Identifier).is_some();

			let Action = Find_Action(Identifier).is_some();

			if !Improper && !Abbreviated && !Action {
				return;
			}

			let Location = format!("{Relative}:{Line}");

			if Improper {
				Counts.Occurrences += 1;

				if Generated {
					Record(&mut Counts.Generated_Words, Identifier, &Location);
				} else {
					Record(&mut Counts.Words, Identifier, &Location);
				}
			}

			if Abbreviated {
				if Generated {
					Record(
						&mut Counts.Generated_Abbreviations,

						Identifier,

						&Location,
					);
				} else {
					Record(&mut Counts.Abbreviations, Identifier, &Location);
				}
			}

			if Action {
				if Generated {
					Record(
						&mut Counts.Generated_Action_Names,

						Identifier,

						&Location,
					);
				} else {
					Record(&mut Counts.Action_Names, Identifier, &Location);
				}
			}
		},

		&mut |Line| Triple_Colons.push(Line),
	);

	if !Generated && Rust {
		for Line in Triple_Colons {
			Counts
				.Corrupted_Paths
				.entry(Relative.to_string())
				.or_default()
				.push(format!("{Relative}:{Line}"));
		}
	}
}

/// Scan one source file's identifiers and record non-canonical words.
pub fn Scan_Text(Relative:&str, Text:&str, Counts:&mut Counts) {

	Scan_Text_With(Relative, Text, false, Counts);
}

/// Scan every path component (directories and the file stem).
fn Scan_Path(Relative:&str, Generated:bool, Counts:&mut Counts) {

	let Components:Vec<&str> = Relative.split('/').collect();

	for (Position, Component) in Components.iter().enumerate() {
		let Stem = match Position + 1 == Components.len() {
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
			if Generated {
				Record(&mut Counts.Generated_Words, Stem, Relative);
			} else {
				Record(&mut Counts.Words, Stem, Relative);
			}
		}

		if Find_Abbreviation(Stem).is_some() {
			if Generated {
				Record(&mut Counts.Generated_Abbreviations, Stem, Relative);
			} else {
				Record(&mut Counts.Abbreviations, Stem, Relative);
			}
		}

		if Find_Action(Stem).is_some() {
			if Generated {
				Record(&mut Counts.Generated_Action_Names, Stem, Relative);
			} else {
				Record(&mut Counts.Action_Names, Stem, Relative);
			}
		}
	}
}

/// Scan every first-party source and generator output under `Root`.
pub fn Scan(Root:&Path) -> Counts {

	let mut Counts = Counts::default();

	let Source_Options = Walk_Options {
		Extensions:Some(Extensions),

		Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:Some(Max_Bytes),
	};

	let mut Source_Candidates:Vec<(String, std::path::PathBuf)> = Vec::new();

	for Directory in Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Source_Options) {
			let Relative = Relative_To(Root, &File);

			if Ignored_Prefixes
				.iter()
				.any(|Prefix| Relative.starts_with(*Prefix))

			{
				continue;
			}

			Source_Candidates.push((Relative, File));
		}
	}

	// Each file's path and text scan is independent; scan concurrently on the
	// shared Maintain pool and merge the per-file counts in walk order below so
	// the bounded samples and occurrence totals match a sequential pass.
	let Source_Outcomes:Vec<Counts> =
		::Runtime::Pool::Ordered::Fn::Fn(&Source_Candidates, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_Source_File(
				Relative, File,
			))
		})
		.unwrap_or_else(|_| {
			Source_Candidates
				.iter()
				.map(|(Relative, File)| Scan_Source_File(Relative, File))
				.collect()
		});

	for Local in Source_Outcomes {
		Counts.Files_Scanned += 1;

		Merge_Counts(&mut Counts, Local);
	}

	let Generated_Options = Walk_Options {
		Extensions:Some(Extensions),

		Ignore_Directories:Generated_Ignore_Directories,

		Ignore_File:None,

		Max_Bytes:Some(Max_Bytes),
	};

	let mut Generated_Candidates:Vec<(String, std::path::PathBuf)> =
		Vec::new();

	for Directory in Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Generated_Options) {
			let Relative = Relative_To(Root, &File);

			if Ignored_Prefixes
				.iter()
				.any(|Prefix| Relative.starts_with(*Prefix))

			{
				continue;
			}

			if !Relative
				.split('/')
				.any(|Segment| Segment == "Generated" || Segment == "generated")

			{
				continue;
			}

			Generated_Candidates.push((Relative, File));
		}
	}

	let Generated_Outcomes:Vec<Counts> =
		::Runtime::Pool::Ordered::Fn::Fn(&Generated_Candidates, |(Relative, File)| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan_Generated_File(
				Relative, File,
			))
		})
		.unwrap_or_else(|_| {
			Generated_Candidates
				.iter()
				.map(|(Relative, File)| Scan_Generated_File(Relative, File))
				.collect()
		});

	for Local in Generated_Outcomes {
		Counts.Generated_Files_Scanned += 1;

		Merge_Counts(&mut Counts, Local);
	}

	Counts
}

/// Scan one source file's path and text into its own counts.
fn Scan_Source_File(Relative:&str, File:&Path) -> Counts {

	let mut Local = Counts::default();

	Scan_Path(Relative, false, &mut Local);

	if let Ok(Text) = Read_Text(File) {
		Scan_Text_With(Relative, &Text, false, &mut Local);
	}

	Local
}

/// Scan one generated file's path and text into its own counts.
fn Scan_Generated_File(Relative:&str, File:&Path) -> Counts {

	let mut Local = Counts::default();

	Scan_Path(Relative, true, &mut Local);

	if let Ok(Text) = Read_Text(File) {
		Scan_Text_With(Relative, &Text, true, &mut Local);
	}

	Local
}

/// Merge one file's counts into the aggregate in walk order, preserving the
/// eight-sample caps and corrupted-path rows.
fn Merge_Counts(Target:&mut Counts, Local:Counts) {

	Target.Occurrences += Local.Occurrences;

	for (Word, Samples) in Local.Words {
		for Sample in Samples {
			Record(&mut Target.Words, &Word, &Sample);
		}
	}

	for (Word, Samples) in Local.Abbreviations {
		for Sample in Samples {
			Record(&mut Target.Abbreviations, &Word, &Sample);
		}
	}

	for (Word, Samples) in Local.Action_Names {
		for Sample in Samples {
			Record(&mut Target.Action_Names, &Word, &Sample);
		}
	}

	for (Word, Samples) in Local.Generated_Words {
		for Sample in Samples {
			Record(&mut Target.Generated_Words, &Word, &Sample);
		}
	}

	for (Word, Samples) in Local.Generated_Abbreviations {
		for Sample in Samples {
			Record(&mut Target.Generated_Abbreviations, &Word, &Sample);
		}
	}

	for (Word, Samples) in Local.Generated_Action_Names {
		for Sample in Samples {
			Record(&mut Target.Generated_Action_Names, &Word, &Sample);
		}
	}

	for (Path, Samples) in Local.Corrupted_Paths {
		Target.Corrupted_Paths.entry(Path).or_default().extend(Samples);
	}
}

/// Read one baseline array; missing optional arrays are empty, and a missing
/// required `Words` array is an error.
fn Read_Word_Set(
	Value:&serde_json::Value,

	Key:&str,

	Required:bool,

	Report:&mut Report::Report,
) -> Option<BBTreeSet<String>> {

	match Value.get(Key) {
		Some(Rows) => {
			match Rows.as_array() {
				Some(Rows) => {
					Some(
						Rows.iter()
							.filter_map(|Row| Row.as_str().map(str::to_string))
							.collect::<BBTreeSet<String>>(),
					)
				},

				None => {
					Report.Error(
						"parse ratchet baseline",

						&format!("{Baseline_Relative} has a non-array `{Key}`"),
					);

					None
				},
			}
		},

		None if Required => {
			Report.Error(
				"parse ratchet baseline",

				&format!("{Baseline_Relative} has no `{Key}` array"),
			);

			None
		},

		None => Some(BBTreeSet::new()),
	}
}

fn Read_Baseline(
	Path:&Path,

	Require_Words:bool,

	Report:&mut Report::Report,
) -> Option<Baseline_Sets> {

	let Value = match Read_JSON(Path) {
		Ok(Value) => Value,

		Err(Error) => {
			Report.Error("parse ratchet baseline", &Error);

			return None;
		},
	};

	Some(Baseline_Sets {
		Words:Read_Word_Set(&Value, "Words", Require_Words, Report)?,

		Abbreviations:Read_Word_Set(&Value, "Abbreviations", false, Report)?,

		Action_Names:Read_Word_Set(&Value, "Action_Names", false, Report)?,

		Generated_Words:Read_Word_Set(
			&Value,

			"Generated_Words",

			false,

			Report,
		)?,

		Generated_Abbreviations:Read_Word_Set(
			&Value,

			"Generated_Abbreviations",

			false,

			Report,
		)?,

		Generated_Action_Names:Read_Word_Set(
			&Value,

			"Generated_Action_Names",

			false,

			Report,
		)?,
	})
}

/// Removal-only intersection: keep existing allowed entries that still occur.
fn Intersect(
	Allowed:&BBTreeSet<String>,

	Found:&BBTreeMap<String, Vec<String>>,
) -> BBTreeSet<String> {

	Allowed
		.iter()
		.filter(|Word| Found.contains_key(Word.as_str()))
		.cloned()
		.collect()
}

fn Stale_Count(
	Allowed:&BBTreeSet<String>,

	Found:&BBTreeMap<String, Vec<String>>,
) -> usize {

	Allowed.iter().filter(|Word| !Found.contains_key(Word.as_str())).count()
}

fn Legacy_Count(
	Allowed:&BBTreeSet<String>,

	Found:&BBTreeMap<String, Vec<String>>,
) -> usize {

	Allowed.iter().filter(|Word| Found.contains_key(Word.as_str())).count()
}

fn Report_New<F:Fn(&str) -> String>(
	Report:&mut Report::Report,

	Label:&str,

	Found:&BBTreeMap<String, Vec<String>>,

	Allowed:&BBTreeSet<String>,

	Suggest:F,
) -> usize {

	let mut New_Count = 0usize;

	for (Word, Samples) in Found {
		if Allowed.contains(Word) {
			continue;
		}

		New_Count += 1;

		Report.Warn(
			&format!("{Label}: {Word}"),

			&format!(
				"use `{}`; samples: {}",

				Suggest(Word.as_str()),

				Sample(Samples, 6)
			),
		);
	}

	New_Count
}

/// Run the acronym, full-word and action naming ratchet; returns a report.
pub fn Run(Options:&Options::ValidateModelOptionsRow) -> Report::Report {

	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("acronym-naming");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Counts = Scan(&Root);

	Report.Info(
		"naming scan",

		&format!(
			"{} source file(s) and {} generated file(s) scanned; {} acronym candidate(s), {} abbreviation candidate(s), {} action-name candidate(s); {} generated acronym candidate(s), {} generated abbreviation candidate(s), {} generated action-name candidate(s); {} acronym occurrence(s)",

			Counts.Files_Scanned,

			Counts.Generated_Files_Scanned,

			Counts.Words.len(),

			Counts.Abbreviations.len(),

			Counts.Action_Names.len(),

			Counts.Generated_Words.len(),

			Counts.Generated_Abbreviations.len(),

			Counts.Generated_Action_Names.len(),

			Counts.Occurrences,
		),
	);

	for Samples in Counts.Corrupted_Paths.values() {
		for Site in Samples {
			Report.Error(
				"invalid triple-colon token",

				&format!(
					"{Site}: `:::` outside comments and literals is invalid Rust (rustfmt `space_after_colon = false` collapses `Field: ::Crate::Path`)"
				),
			);
		}
	}

	if Options.Update_Baseline {
		let Existing = if Is_File(&Baseline_Path) {
			match Read_Baseline(&Baseline_Path, false, &mut Report) {
				Some(Sets) => Sets,

				None => return Report,
			}
		} else {
			Baseline_Sets::default()
		};

		let Words = Intersect(&Existing.Words, &Counts.Words);

		let Abbreviations =
			Intersect(&Existing.Abbreviations, &Counts.Abbreviations);

		let Action_Names =
			Intersect(&Existing.Action_Names, &Counts.Action_Names);

		let Generated_Words =
			Intersect(&Existing.Generated_Words, &Counts.Generated_Words);

		let Generated_Abbreviations = Intersect(
			&Existing.Generated_Abbreviations,

			&Counts.Generated_Abbreviations,
		);

		let Generated_Action_Names = Intersect(
			&Existing.Generated_Action_Names,

			&Counts.Generated_Action_Names,
		);

		let Value = serde_json::json!({
			"Abbreviations": Abbreviations.iter().cloned().collect::<Vec<String>>(),
			"Action_Names": Action_Names.iter().cloned().collect::<Vec<String>>(),
			"GeneratedBy": "Maintain Validate --Only acronym-naming --UpdateBaseline",
			"Generated_Abbreviations": Generated_Abbreviations.iter().cloned().collect::<Vec<String>>(),
			"Generated_Action_Names": Generated_Action_Names.iter().cloned().collect::<Vec<String>>(),
			"Generated_Words": Generated_Words.iter().cloned().collect::<Vec<String>>(),
			"Note": "Removal-only baseline for the naming ratchet: legacy acronym, abbreviation, action-name and generated-output identifiers allowed by the baseline. New findings are reported as warnings and are never added by --UpdateBaseline; rename the producer or record external/upstream provenance explicitly in Acronym_Naming.rs.",
			"Schema": 2,
			"Words": Words.iter().cloned().collect::<Vec<String>>(),
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info(
				"baseline updated",

				&format!(
					"removal-only: {} word(s), {} abbreviation(s), {} action name(s), {} generated word(s), {} generated abbreviation(s), {} generated action name(s) retained",

					Words.len(),

					Abbreviations.len(),

					Action_Names.len(),

					Generated_Words.len(),

					Generated_Abbreviations.len(),

					Generated_Action_Names.len(),
				),
			),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	let Allowed = if Is_File(&Baseline_Path) {
		match Read_Baseline(&Baseline_Path, true, &mut Report) {
			Some(Sets) => Sets,

			None => return Report,
		}
	} else {
		Report.Error(
			"ratchet baseline",

			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only acronym-naming --UpdateBaseline`"
			),
		);

		return Report;
	};

	let New_Total = Report_New(
		&mut Report,

		"new acronym debt",

		&Counts.Words,

		&Allowed.Words,

		Normalize,
	) + Report_New(
		&mut Report,

		"new abbreviated name",

		&Counts.Abbreviations,

		&Allowed.Abbreviations,

		Normalize_Abbreviation,
	) + Report_New(
		&mut Report,

		"new action name",

		&Counts.Action_Names,

		&Allowed.Action_Names,

		Normalize_Action,
	) + Report_New(
		&mut Report,

		"new generated acronym debt",

		&Counts.Generated_Words,

		&Allowed.Generated_Words,

		Normalize,
	) + Report_New(
		&mut Report,

		"new generated abbreviated name",

		&Counts.Generated_Abbreviations,

		&Allowed.Generated_Abbreviations,

		Normalize_Abbreviation,
	) + Report_New(
		&mut Report,

		"new generated action name",

		&Counts.Generated_Action_Names,

		&Allowed.Generated_Action_Names,

		Normalize_Action,
	);

	let Legacy_Total = Legacy_Count(&Allowed.Words, &Counts.Words)

		+ Legacy_Count(&Allowed.Abbreviations, &Counts.Abbreviations)

		+ Legacy_Count(&Allowed.Action_Names, &Counts.Action_Names)

		+ Legacy_Count(&Allowed.Generated_Words, &Counts.Generated_Words)

		+ Legacy_Count(
			&Allowed.Generated_Abbreviations,

			&Counts.Generated_Abbreviations,
		)

		+ Legacy_Count(
			&Allowed.Generated_Action_Names,

			&Counts.Generated_Action_Names,
		);

	let Stale_Total = Stale_Count(&Allowed.Words, &Counts.Words)

		+ Stale_Count(&Allowed.Abbreviations, &Counts.Abbreviations)

		+ Stale_Count(&Allowed.Action_Names, &Counts.Action_Names)

		+ Stale_Count(&Allowed.Generated_Words, &Counts.Generated_Words)

		+ Stale_Count(
			&Allowed.Generated_Abbreviations,

			&Counts.Generated_Abbreviations,
		)

		+ Stale_Count(
			&Allowed.Generated_Action_Names,

			&Counts.Generated_Action_Names,
		);

	if New_Total == 0 {
		Report.Pass(
			"no new naming debt",

			&format!(
				"{Legacy_Total} legacy baseline entries remain allowed; {Stale_Total} stale baseline entries can be removed with --UpdateBaseline"
			),
		);
	} else {
		Report.Info(
			"new naming debt",

			&format!(
				"{New_Total} finding(s) absent from the removal-only baseline; rename the producer or review external/upstream provenance"
			),
		);
	}

	Report
}
