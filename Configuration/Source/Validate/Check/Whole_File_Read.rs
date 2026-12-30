//! # Validate::Check::Whole_File_Read: whole-file reads must not feed pure hash, compare or copy paths
//!
//! ## Contract
//!
//! - Scans every first-party `.rs` file under every `Source` and
//!   `Configuration/Source` directory discovered in the `Element` and
//!   `Substrate` crate subtrees of the Land root (honoring workspace `exclude`
//!   entries), skipping unit-test files (`Tests.rs`, `tests.rs`, `_Test.rs`,
//!   `/Tests/`) and generated, documentation, build and cache directories.
//! - Reports `no-whole-file-hash-compare-reads` for a whole-file read
//!   (`std::fs::read`, `fs::read`, `std::fs::read_to_string`,
//!   `fs::read_to_string`) whose statement window also feeds:
//!   a digest or token scan (`Digest::Bytes::Fn`, `Hash::Digest(`,
//!   `Hash_Bytes::Fn`, `Rest_Cache::Digest(`, `.windows(`, `File::Same::Fn`), a
//!   comparison of the read-bound variable (`==`/`!=`), or a byte copy
//!   (`WriteChangedBytes::Fn`, `WriteAtomicBytes::Fn`, `CopyChanged::Fn`).
//! - `Allowed` lists the documented contract-required bytes/text APIs that
//!   legitimately read a whole file; every other hit must move to
//!   `Hosted::Digest::Stream::{Read, Read_Into, Writer}`, `Hosted::File::Same`,
//!   `Hosted::File::CopyChanged` or `Hosted::File::WriteChanged`.
//!
//! ## Limits
//!
//! - Heuristic line-window scan of masked code (string/char literals and line
//!   comments removed); it looks 16 lines past the read call, so an
//!   unrelated digest/compare in that window can be reported and a comparison
//!   farther away can be missed.
//! - Generated, documentation, build and cache directories are not scanned.
//! - `read_to_end` on decoders, pipes, archive entries and bounded readers is
//!   not treated as a whole-file read; only `std::fs::read`, `fs::read`,
//!   `std::fs::read_to_string` and `fs::read_to_string` sites are reported.
//! - Inline `#[cfg(test)]` modules inside production files are not excluded;
//!   contract tests that read bytes must be documented in `Allowed` or use the
//!   streaming owners.

/// Documented contract-required whole-file reads: `(relative path, reason)`.
pub const Allowed:&[(&str, &str)] = &[
	(
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Prepare.rs",
		"stage state distinguishes a missing marker from stale marker text",
	),
	(
		"Element/Maintain/Configuration/Source/Console/Condense.rs",
		"digests rendered UTF-8 text through Projective::File::Digest_Of and reports change provenance, not raw bytes",
	),
	(
		"Element/Maintain/Configuration/Source/Gate/Check/Surface/Mountain_Source_Generated_Check.rs",
		"gate report distinguishes missing/unreadable from changed generated files",
	),
	(
		"Element/Maintain/Configuration/Source/Script/Build/Marker.rs",
		"profile marker comparison trims trailing whitespace from the stored text",
	),
	(
		"Element/Maintain/Configuration/Source/Template/NPMrc/Write.rs",
		"distinguishes non-NotFound read errors before WriteChanged and skips identical text",
	),
	(
		"Element/Maintain/Configuration/Source/Template/Run/Fn.rs",
		"maps NotFound to a new file and other read errors to Enum::IO before WriteChanged",
	),
	(
		"Element/Maintain/Configuration/Source/Template/TsconfigCheck/Write.rs",
		"propagates read errors and compares rendered tsconfig text before WriteChanged",
	),
	(
		"Element/Maintain/Configuration/Source/Tools/NLS/Projection.rs",
		"drift report distinguishes missing, unreadable and stale projections",
	),
	(
		"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",
		"validator report distinguishes unreadable, stale and fresh generated Commands text",
	),
	(
		"Element/Maintain/Configuration/Source/Validate/Check/Object_Ownership.rs",
		"validator report distinguishes unreadable, stale and fresh generated projections",
	),
	(
		"Element/Maintain/Format/Source/Rule/Markdown.rs",
		"Markdown rule reads UTF-8 text, transforms it and writes it back",
	),
	(
		"Element/Maintain/Generator/Source/Codegen/Output/Eliminated/Stage/ImplApplyStage.rs",
		"distinguishes non-NotFound read errors from a missing file and compares prepared bytes",
	),
	(
		"Element/Maintain/Transfer/Source/Copy/Plan/Same.rs",
		"distinguishes missing target (false) from unreadable source or target IO errors",
	),
	(
		"Element/Maintain/Verify/Source/Replay/Fn.rs",
		"divergence report shows both read results, including the bytes, for each side",
	),
	(
		"Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue/NotifySavedConfiguration.rs",
		"reads saved settings text to parse and diff changed keys; equality is only an early-out",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Filesystem/Relocate.rs",
		"conformance diagnostics include the actual target bytes read",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Filesystem/WriteFile.rs",
		"conformance diagnostics compare direct and fast-path bytes with Expected and report actual bytes",
	),
	(
		"Element/Rest/Configuration/Source/Artifact/Inline.rs",
		"distinguishes non-NotFound and invalid-UTF-8 destination read errors before WriteChanged; text equality is only the unchanged fast path",
	),
	(
		"Element/Rest/Configuration/Source/Extension/Packages/Incremental.rs",
		"Archive_Of verifies placed files and returns canonical Tree_Archive::Encode bytes stored in the shared tree-cache record; the archive payload is contract-required",
	),
	(
		"Element/Rest/Configuration/Source/Fact/Scan/Run/Source.rs",
		"the Source row contract carries full UTF-8 Text consumed by collectors and parsers; the index fast path skips reads when unchanged",
	),
	(
		"Element/Rest/Configuration/Source/Fact/Scan/Run/With.rs",
		"the Source row contract carries full UTF-8 Text consumed by collectors and parsers; the index fast path skips reads when unchanged",
	),
	(
		"Element/Rest/Configuration/Source/Test/Build/Cache.rs",
		"compiled code and source-map text are cached as content and restored on cache hits; their digests derive from the same text",
	),
	(
		"Substrate/Constructive/Source/Requirement/Requirements_Test/Models/maintain_model_current.rs",
		"Build requirement compares Maintain's external model projection text with default-empty missing semantics",
	),
	(
		"Substrate/Hosted/Source/Cache/Object.rs",
		"Cache::Object::Read_In returns verified object bytes by contract; a Vec<u8> return must buffer the whole object, while Store_Path and Matches stream",
	),
	(
		"Substrate/Projective/Source/File/Gate.rs",
		"model projection gate distinguishes missing from stale text with distinct errors",
	),
];

/// Directory names never scanned.
const Ignore_Directories:&[&str] = &[
	"node_modules",
	"Target",
	"target",
	".git",
	"dist",
	"Generated",
	"Documentation",
	"coverage",
];

/// Report whole-file reads that feed pure hash, compare or copy paths.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("whole-file-read");

	let mut Violations:Vec<String> = Vec::new();

	for Source_Root in Source_Roots(&Root) {
		for File in Walk(
			&Source_Root,
			&Walk_Options {
				Extensions:Some(&[".rs"]),

				Ignore_Directories,

				Ignore_File:None,

				Max_Bytes:None,
			},
		) {
			let Relative = Relative_To(&Root, &File);

			if Is_Unit_Test(&Relative) {
				continue;
			}

			if Allowed.iter().any(|(Path, _)| *Path == Relative.as_str()) {
				continue;
			}

			let Text = match Read_Text(&File) {
				Ok(Text) => Text,

				Err(Why) => {
					Out.Check("readable", false, &Why);

					continue;
				},
			};

			let Raw:Vec<&str> = Text.lines().collect();

			let Masked:Vec<String> =
				Raw.iter().map(|Each| Mask(Each)).collect();

			for Index in 0..Masked.len() {
				if !Has_Read_Call(&Masked[Index]) {
					continue;
				}

				let End = (Index + 16).min(Masked.len());

				let Window = &Masked[Index..End];

				let Joined = Window.join("\n");

				let mut Reasons:Vec<String> = Vec::new();

				for Marker in [
					"Digest::Bytes::Fn",
					"Hash::Digest(",
					"Hash_Bytes::Fn",
					"Rest_Cache::Digest(",
					".windows(",
					"File::Same::Fn",
				] {
					if Joined.contains(Marker) {
						Reasons.push(String::from("hash/scan"));

						break;
					}
				}

				for Variable in Bound_Variables(&Masked, Index, Window) {
					if Window.iter().any(|Line| Compares(Line, &Variable)) {
						Reasons.push(format!("compare:{Variable}"));
					}

					if Window.iter().any(|Line| Copies(Line, &Variable)) {
						Reasons.push(format!("copy:{Variable}"));
					}
				}

				Reasons.sort();

				Reasons.dedup();

				if !Reasons.is_empty() {
					Violations.push(format!(
						"{Relative}:{}: [{}] {}",
						Index + 1,
						Reasons.join(","),
						Raw[Index].trim()
					));
				}
			}
		}
	}

	Violations.sort();

	if Violations.is_empty() {
		Out.Check(
			"no-whole-file-hash-compare-reads",

			true,

					"no whole-file reads feed hash, compare or copy paths in Element/Substrate Source",
		);
	} else {
		for Each in &Violations {
			Out.Check(
				"no-whole-file-hash-compare-reads",

				false,

				&format!(
					"{Each}: use Hosted::Digest::Stream::Read / Hosted::File::Same / CopyChanged / WriteChanged, or document the contract-required API in Whole_File_Read::Allowed"
				),
			);
		}
	}

	Out
}

/// Whether `Relative` is a unit-test file outside the guard.
fn Is_Unit_Test(Relative:&str) -> bool {
	Relative.contains("/Tests/")
		|| Relative.ends_with("/Tests.rs")
		|| Relative.ends_with("/tests.rs")
		|| Relative.ends_with("_Test.rs")
}

/// Whether one masked code line contains a whole-file read call.
fn Has_Read_Call(Line:&str) -> bool {
	[
		"std::fs::read(",
		"std::fs::read_to_string(",
		"fs::read(",
		"fs::read_to_string(",
	]
	.iter()
	.any(|Needle| Contains_Call(Line, Needle))
}

/// Whether `Line` contains `Needle` not preceded by an identifier character
/// (so `fs::read(` does not match inside another path).
fn Contains_Call(Line:&str, Needle:&str) -> bool {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Needle) {
		let Before = Rest[..At].chars().next_back();

		if !Before.is_some_and(|Each| Each.is_alphanumeric() || Each == '_') {
			return true;
		}

		Rest = &Rest[At + 1..];
	}

	false
}

/// Every `Source` and `Configuration/Source` directory below the `Element`
/// and `Substrate` crate subtrees of `Root`, honoring workspace excludes.
fn Source_Roots(Root:&Path) -> Vec<PathBuf> {
	let Excluded = Hosted::Workspace::Exclude_List(Root);

	let mut Out:Vec<PathBuf> = Vec::new();

	for Parent in ["Element", "Substrate"] {
		Discover(Root, &Root.join(Parent), 0, &Excluded, &mut Out);
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Collect source roots under one crate subtree, skipping non-source trees.
fn Discover(
	Root:&Path,

	At:&Path,

	Depth:usize,

	Excluded:&[String],

	Out:&mut Vec<PathBuf>,
) {
	if Depth > 4 || !At.is_dir() {
		return;
	}

	let Relative = Relative_To(Root, At);

	if Hosted::Workspace::Excludes(Excluded, &Relative) {
		return;
	}

	for Candidate in ["Configuration/Source", "Source"] {
		let Dir = At.join(Candidate);

		if Dir.is_dir()
			&& !Hosted::Workspace::Excludes(
				Excluded,
				&Relative_To(Root, &Dir),
			)
		{
			Out.push(Dir);
		}
	}

	let Children:Vec<PathBuf> = Hosted::Walk::Entries::Fn(At)
		.into_iter()
		.filter(|Each| Each.is_dir())
		.collect();

	for Child in Children {
		let Some(Name) = Child.file_name().and_then(|Each| Each.to_str()) else {
			continue;
		};

		if Ignore_Directories.contains(&Name)
			|| matches!(
				Name,
				"Configuration"
					| "Source"
					| "Documentation"
					| "Test"
					| "tests"
					| "Tests"
			)
		{
			continue;
		}

		Discover(Root, &Child, Depth + 1, Excluded, Out);
	}
}

/// Variable names bound to the read call on its line or first match arms.
fn Bound_Variables(Masked:&[String], Index:usize, Window:&[String]) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Prefix in ["let ", "if let "] {
		if let Some(At) = Masked[Index].find(Prefix) {
			let mut Rest = &Masked[Index][At + Prefix.len()..];

			Rest = Rest.trim_start();

			Rest = Rest.strip_prefix("mut ").unwrap_or(Rest);

			for Wrapper in ["Ok(", "Some("] {
				Rest = Rest.strip_prefix(Wrapper).unwrap_or(Rest);
			}

			let Name:String = Rest
				.chars()
				.take_while(|Each| Each.is_alphanumeric() || *Each == '_')
				.collect();

			if !Name.is_empty() {
				Out.push(Name);
			}
		}
	}

	for Line in Window.iter().take(4) {
		for Wrapper in ["Ok(", "Some("] {
			let mut Rest = Line.as_str();

			while let Some(At) = Rest.find(Wrapper) {
				let Tail = &Rest[At + Wrapper.len()..];

				let Name:String = Tail
					.chars()
					.take_while(|Each| Each.is_alphanumeric() || *Each == '_')
					.collect();

				if !Name.is_empty() {
					Out.push(Name);
				}

				Rest = Tail;
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Whether `Line` compares `Variable` with `==` or `!=`.
fn Compares(Line:&str, Variable:&str) -> bool {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Variable) {
		let Before = Rest[..At].chars().next_back();

		let After = &Rest[At + Variable.len()..];

		let After_Char = After.chars().next();

		if !Before.is_some_and(|Each| Each.is_alphanumeric() || Each == '_')
			&& !After_Char
				.is_some_and(|Each| Each.is_alphanumeric() || Each == '_')
		{
			let Before = Rest[..At].trim_end();

			let After = After.trim_start();

			let After = After
				.strip_prefix(".as_deref()")
				.unwrap_or(After)
				.trim_start();

			if After.starts_with("==")
				|| After.starts_with("!=")
				|| Before.ends_with("==")
				|| Before.ends_with("!=")
			{
				return true;
			}
		}

		Rest = &Rest[At + 1..];
	}

	false
}

/// Whether `Line` passes `Variable` to a whole-byte write/copy owner.
fn Copies(Line:&str, Variable:&str) -> bool {
	let Mentions = [
		"WriteChangedBytes::Fn",
		"WriteAtomicBytes::Fn",
		"CopyChanged::Fn",
	]
	.iter()
		.any(|Marker| Line.contains(*Marker));

	if !Mentions {
		return false;
	}

	let mut Rest = Line;

	while let Some(At) = Rest.find(Variable) {
		let Before = Rest[..At].chars().next_back();

		let After = &Rest[At + Variable.len()..];

		let After_Char = After.chars().next();

		if !Before.is_some_and(|Each| Each.is_alphanumeric() || Each == '_')
			&& !After_Char
				.is_some_and(|Each| Each.is_alphanumeric() || Each == '_')
		{
			return true;
		}

		Rest = &Rest[At + 1..];
	}

	false
}

/// Mask string/char literals and line comments so patterns match code only.
fn Mask(Line:&str) -> String {
	let mut Out = String::new();

	let Chars:Vec<char> = Line.chars().collect();

	let mut Index = 0usize;

	let mut In_String = false;

	while Index < Chars.len() {
		let Current = Chars[Index];

		let Next = Chars.get(Index + 1).copied();

		if In_String {
			if Current == '\\' {
				Index += 2;

				continue;
			}

			if Current == '"' {
				In_String = false;

				Out.push('"');
			}

			Index += 1;

			continue;
		}

		if Current == '/' && Next == Some('/') {
			break;
		}

		if Current == '"' {
			In_String = true;

			Out.push('"');

			Index += 1;

			continue;
		}

		if Current == '\'' {
			if Chars.get(Index + 1) == Some(&'\\') {
				Index += 3;

				if Chars.get(Index) == Some(&'\'') {
					Index += 1;
				}

				continue;
			}

			if Chars.get(Index + 2) == Some(&'\'') {
				Index += 3;

				continue;
			}

			Out.push(Current);

			Index += 1;

			continue;
		}

		Out.push(Current);

		Index += 1;
	}

	Out
}

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};
