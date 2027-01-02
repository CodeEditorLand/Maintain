//! # Validate::Check::Dependency_Graph: static Cargo dependency graph checks
//!
//! ## Contract
//!
//! - Reads the root `Cargo.toml` `[workspace]` (`members` and `exclude` through
//!   `Hosted::Workspace::Parse`; `[workspace.dependencies]` values for the
//!   consistency checks) and every member manifest, then classifies each member
//!   `.rs` file into normal, test or build scope:
//!   - test scope: files under the member's top-level `Test/` or `tests/`
//!     integration-test directories, declared `[[test]]` targets, and modules
//!     declared through `#[cfg(test)]` (or an `all(...)` requiring `test`),
//!     including their child modules and `include!` targets; `#[cfg(test)]`
//!     items inside a normal file route their identifiers to test scope;
//!   - build scope: the declared `package.build` script, `build.rs`,
//!     `Configuration/Build/**`, `build/**`, plus files reached through `#[path
//!     = "..."]` or `include!("...")` from a build-scope file;
//!   - normal scope: everything else (including normal library modules under
//!     `Source/Test/**` declared without `#[cfg(test)]` and generated Rust
//!     compiled into the crate).
//! - A workspace member's usage walk excludes every nested workspace member
//!   crate root declared in the root `[workspace] members` list, so a leaf
//!   crate's identifiers never satisfy its parent's dependency checks.
//! - Dependency usage is a token-aware identifier scan (comments and strings
//!   skipped, shared with `Validate::Check::Acronym_Naming`). A dependency key
//!   is matched by its crate-root identifier (`-` → `_`); an optional
//!   dependency referenced by a feature (`dep:key`, `key/feature`,
//!   `key?/feature`) counts as used.
//! - Checks (report-only `Warning` rows, so a false positive from a macro,
//!   generated code or a build-driver feature never fails the gate):
//!   - unused normal, dev and build dependencies;
//!   - test-only leakage: a normal dependency referenced only from test scope;
//!   - feature integrity: `dep:`, `dep/feature`, `dep?/feature` and bare
//!     feature items resolve; `required-features` resolve;
//!   - workspace consistency: `workspace = true` resolves in
//!     `[workspace.dependencies]`; a member `default-features = false` that the
//!     workspace entry overrides is reported; unreferenced workspace
//!     dependencies are `Info`;
//!   - dead features: a declared non-`default` feature never named by `feature
//!     = "..."` in its own source, never in its own `required-features`, never
//!     named by another feature's bare item and never named as a cross-member
//!     `dep/Feature`.
//! - Ratchet: `legacy_direct_deps` counts non-dev direct `oxc_*`, `tsrs_*` and
//!   `lightningcss` dependencies outside `Substrate/Syntactic` and `hex` /
//!   `sha2` outside `Substrate/Hosted`. A count above the checked-in baseline
//!   is a `Warning`; below it is `Info` progress.
//! - Baseline update: `Maintain Validate --Only dependency-graph
//!   --UpdateBaseline` writes `Element/Maintain/Configuration/Validate/
//!   Baseline/dependency-graph.json`; every other path is read-only.
//!
//! ## Limits
//!
//! - Macro-generated references, `CARGO_FEATURE_*` reads, and dependencies used
//!   only through a derive macro without naming the crate are not modelled; the
//!   checks are report-only until the baseline is clean.
//! - Module test scope follows external `mod Name;` declarations resolved from
//!   the member's lib/bin/test roots (`#[path = "..."]` modules are treated
//!   like `mod.rs`, so their children are siblings), `include!` targets inherit
//!   the including item's scope, and files outside the reachable module graph
//!   fall back to physical stem-directory resolution; declarations inside
//!   inline `mod { ... }` blocks and macro bodies are not parsed.
//! - Target-specific dependency tables are merged with the top-level tables;
//!   duplicate declarations of the same key in the same kind are counted once.
//! - Cross-member feature references are matched by feature name, not by
//!   resolving the dependency to its owning member.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{
	Options,
	Parse::TOML::{Feature_Table, TOML},
	Report,
	Repository::{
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

/// Relative path of the dependency-graph ratchet baseline.
pub const Baseline_Relative: &str =
	"Element/Maintain/Configuration/Validate/Baseline/dependency-graph.json";

/// Directories never descended into while scanning member sources.
const Ignore_Directories: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	"dist",
	"coverage",
	".turbo",
	".astro",
	"Documentation",
];

/// Largest member source file scanned.
const Max_Bytes: u64 = 4 * 1024 * 1024;

/// One declared dependency of one member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
	/// Dependency key as written in the manifest.
	pub Key: String,

	/// Crate-root identifier used in source (`-` → `_`).
	pub Identifier: String,

	/// `normal`, `dev` or `build`.
	pub Kind: &'static str,

	/// `optional = true`.
	pub Optional: bool,

	/// `workspace = true`.
	pub Workspace: bool,

	/// Explicit `default-features` value when present.
	pub Default_Features: Option<bool>,
}

/// One parsed workspace member.
#[derive(Debug, Clone, Default)]
pub struct Member {
	/// Member directory relative to the workspace root, forward slashes.
	pub Relative: String,

	/// `[package].name`.
	pub Package: String,

	/// Declared build script path relative to the member directory.
	pub Build_Script: Option<String>,

	/// Declared dependencies in manifest order.
	pub Dependencies: Vec<Dependency>,

	/// `[features]` name → items.
	pub Features: BBTreeMap<String, Vec<String>>,

	/// `required-features` of tests, bins, benches and examples.
	pub Required_Features: Vec<String>,

	/// Crate root source paths relative to the member directory (lib, bins,
	/// tests).
	pub Crate_Roots: BBTreeSet<String>,

	/// Declared `[[test]]` target paths relative to the member directory.
	pub Test_Targets: BBTreeSet<String>,
}

/// One external module declaration (`mod Name;`) in a member source file.
#[derive(Debug, Clone)]
struct Module_Declaration {
	/// Member-relative POSIX path of the declaring file.
	Declaring: String,

	/// Declared module name.
	Name: String,

	/// Explicit `#[path = "..."]` value when present.
	Path_Attr: Option<String>,

	/// Whether the declaration is gated by `#[cfg(test)]`.
	Cfg_Test: bool,
}

/// One resolved external module declaration.
#[derive(Debug, Clone)]
struct Resolved_Module_Declaration {
	/// Member-relative POSIX path of the declaring file.
	Declaring: String,

	/// Member-relative POSIX path of the declared module file.
	Target: String,

	/// Whether the declaration is gated by `#[cfg(test)]`.
	Cfg_Test: bool,
}

/// One resolved `include!("...")` target in a member source file.
#[derive(Debug, Clone)]
struct Include_Declaration {
	/// Member-relative POSIX path of the including file.
	Declaring: String,

	/// Member-relative POSIX path of the included file.
	Target: String,

	/// Whether the include sits inside a `#[cfg(test)]` item.
	Cfg_Test: bool,
}

/// Result of one dependency-graph scan.
#[derive(Debug, Clone, Default)]
pub struct Findings {
	/// Members parsed.
	pub Members: usize,

	/// Dependency declarations examined.
	pub Dependencies: usize,

	/// Normal dependencies with no normal-scope reference.
	pub Unused: Vec<String>,

	/// Normal dependencies referenced only from test scope.
	pub Test_Only: Vec<String>,

	/// Feature and `required-features` resolution problems.
	pub Feature_Problems: Vec<String>,

	/// `workspace = true` / `default-features` consistency problems.
	pub Workspace_Problems: Vec<String>,

	/// Declared features never referenced.
	pub Dead_Features: Vec<String>,

	/// Unreferenced `[workspace.dependencies]` keys.
	pub Unreferenced_Workspace: Vec<String>,

	/// Non-dev direct legacy toolkit dependency declarations outside owners.
	pub Legacy_Direct: usize,

	/// Sample `member: kind key` rows for the legacy ratchet.
	pub Legacy_Samples: Vec<String>,
}

fn String_Array(Value: Option<&toml::Value>) -> Vec<String> {
	Value
		.and_then(toml::Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(toml::Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

fn Dependency_Tables<'a>(
	Manifest: &'a toml::Value,

	Section: &str,
) -> Vec<&'a toml::value::Table> {
	let mut Out: Vec<&'a toml::value::Table> = Vec::new();

	if let Some(Table) = Manifest.get(Section).and_then(toml::Value::as_table) {
		Out.push(Table);
	}

	if let Some(Targets) =
		Manifest.get("target").and_then(toml::Value::as_table)
	{
		for (_, Target) in Targets {
			if let Some(Table) =
				Target.get(Section).and_then(toml::Value::as_table)
			{
				Out.push(Table);
			}
		}
	}

	Out
}

fn Parse_Dependencies(Manifest: &toml::Value) -> Vec<Dependency> {
	let mut Seen: BBTreeSet<(String, &'static str)> = BBTreeSet::new();

	let mut Out: Vec<Dependency> = Vec::new();

	for (Section, Kind) in [
		("dependencies", "normal"),
		("dev-dependencies", "dev"),
		("build-dependencies", "build"),
	] {
		for Table in Dependency_Tables(Manifest, Section) {
			for (Key, Value) in Table {
				if !Seen.insert((Key.clone(), Kind)) {
					continue;
				}

				let (Optional, Workspace, Default_Features) =
					match Value.as_table() {
						Some(Spec) => {
							(
								Spec.get("optional")
									.and_then(toml::Value::as_bool)
									.unwrap_or(false),
								Spec.get("workspace")
									.and_then(toml::Value::as_bool)
									.unwrap_or(false),
								Spec.get("default-features")
									.and_then(toml::Value::as_bool),
							)
						},

						None => (false, false, None),
					};

				Out.push(Dependency {
					Key: Key.clone(),
					Identifier: Key.replace('-', "_"),
					Kind,
					Optional,
					Workspace,
					Default_Features,
				});
			}
		}
	}

	Out
}

fn Parse_Required_Features(Manifest: &toml::Value) -> Vec<String> {
	let mut Out: BBTreeSet<String> = BBTreeSet::new();

	for Section in ["test", "bin", "bench", "example"] {
		if let Some(Entries) =
			Manifest.get(Section).and_then(toml::Value::as_array)
		{
			for Entry in Entries {
				for Feature in String_Array(Entry.get("required-features")) {
					Out.insert(Feature);
				}
			}
		}
	}

	Out.into_iter().collect()
}

fn Parse_Target_Paths(
	Manifest: &toml::Value,

	Directory: &Path,
) -> (BBTreeSet<String>, BBTreeSet<String>) {
	let mut Crate_Roots: BBTreeSet<String> = BBTreeSet::new();

	let mut Test_Targets: BBTreeSet<String> = BBTreeSet::new();

	if let Some(Path) = Manifest
		.get("lib")
		.and_then(|Lib| Lib.get("path"))
		.and_then(toml::Value::as_str)
	{
		Crate_Roots.insert(Normalize_Relative(Path));
	} else if Is_File(&Directory.join("src/lib.rs")) {
		Crate_Roots.insert(String::from("src/lib.rs"));
	}

	for Section in ["bin", "test"] {
		if let Some(Entries) =
			Manifest.get(Section).and_then(toml::Value::as_array)
		{
			for Entry in Entries {
				if let Some(Path) =
					Entry.get("path").and_then(toml::Value::as_str)
				{
					let Normalized = Normalize_Relative(Path);

					Crate_Roots.insert(Normalized.clone());

					if Section == "test" {
						Test_Targets.insert(Normalized);
					}
				}
			}
		}
	}

	if !Manifest
		.get("bin")
		.and_then(toml::Value::as_array)
		.map(|Entries| !Entries.is_empty())
		.unwrap_or(false)
		&& Is_File(&Directory.join("src/main.rs"))
	{
		Crate_Roots.insert(String::from("src/main.rs"));
	}

	(Crate_Roots, Test_Targets)
}

fn Parse_Build_Script(
	Manifest: &toml::Value,

	Directory: &Path,
) -> Option<String> {
	let Relative = match Manifest
		.get("package")
		.and_then(|Package| Package.get("build"))
	{
		Some(toml::Value::String(Path)) => Some(Path.clone()),

		Some(toml::Value::Boolean(false)) => None,

		Some(toml::Value::Boolean(true)) => Some(String::from("build.rs")),

		_ => {
			match Is_File(&Directory.join("build.rs")) {
				true => Some(String::from("build.rs")),

				false => None,
			}
		},
	}?;

	Some(Relative.replace('\\', "/"))
}

fn Normalize_Relative(Value: &str) -> String {
	let Normalized = Value.replace('\\', "/");

	let mut Parts: Vec<&str> = Vec::new();

	for Part in Normalized.split('/') {
		match Part {
			"" | "." => {},

			".." => {
				Parts.pop();
			},

			Other => Parts.push(Other),
		}
	}

	Parts.join("/")
}

fn Join_Relative(Base: &str, Child: &str) -> String {
	match Base.is_empty() {
		true => Normalize_Relative(Child),

		false => Normalize_Relative(&format!("{Base}/{Child}")),
	}
}

fn Is_Nested_Member_Path(Relative: &str, Nested: &[String]) -> bool {
	Nested.iter().any(|Root| {
		Relative == Root || Relative.starts_with(&format!("{Root}/"))
	})
}

fn Attribute_Is_Cfg_Test(Content: &str) -> bool {
	let Compact: String =
		Content.chars().filter(|Each| !Each.is_ascii_whitespace()).collect();

	Compact == "cfg(test)"
		|| (Compact.starts_with("cfg(all(") && Compact.contains("test"))
}

fn Attribute_Path_Value(Content: &str) -> Option<String> {
	let (Name, Value) = Content.split_once('=')?;

	if Name.trim() != "path" {
		return None;
	}

	let Value = Value.trim();

	Value
		.strip_prefix('"')
		.and_then(|Rest| Rest.strip_suffix('"'))
		.map(str::to_string)
}

fn Skip_Block_Comment(Bytes: &[u8], Index: usize) -> usize {
	let Len = Bytes.len();

	let mut Cursor = Index + 2;

	let mut Depth = 1usize;

	while Cursor < Len && Depth > 0 {
		if Bytes[Cursor] == b'/'
			&& Cursor + 1 < Len
			&& Bytes[Cursor + 1] == b'*'
		{
			Depth += 1;

			Cursor += 2;
		} else if Bytes[Cursor] == b'*'
			&& Cursor + 1 < Len
			&& Bytes[Cursor + 1] == b'/'
		{
			Depth -= 1;

			Cursor += 2;
		} else {
			Cursor += 1;
		}
	}

	Cursor
}

fn Skip_Quoted(Bytes: &[u8], Index: usize) -> usize {
	let Len = Bytes.len();

	let mut Cursor = Index + 1;

	while Cursor < Len {
		if Bytes[Cursor] == b'\\' {
			Cursor += 2;

			continue;
		}

		if Bytes[Cursor] == b'"' {
			return Cursor + 1;
		}

		Cursor += 1;
	}

	Len
}

fn Skip_Character(Bytes: &[u8], Index: usize) -> usize {
	let Len = Bytes.len();

	if Index + 2 < Len && Bytes[Index + 2] == b'\'' {
		return Index + 3;
	}

	if Index + 3 < Len && Bytes[Index + 1] == b'\\' && Bytes[Index + 3] == b'\''
	{
		return Index + 4;
	}

	if Index + 1 < Len && Bytes[Index + 1] == b'\\' {
		let mut Cursor = Index + 2;

		while Cursor < Len && Bytes[Cursor] != b'\'' && Bytes[Cursor] != b'\n' {
			Cursor += 1;
		}

		if Cursor < Len && Bytes[Cursor] == b'\'' {
			return Cursor + 1;
		}
	}

	Index + 1
}

fn Skip_Delimited(
	Bytes: &[u8],

	Open: usize,

	Opening: u8,

	Closing: u8,
) -> usize {
	let Len = Bytes.len();

	let mut Cursor = Open + 1;

	let mut Depth = 1usize;

	while Cursor < Len && Depth > 0 {
		let Byte = Bytes[Cursor];

		if Byte == b'/' && Cursor + 1 < Len {
			let Next = Bytes[Cursor + 1];

			if Next == b'/' {
				Cursor += 2;

				while Cursor < Len && Bytes[Cursor] != b'\n' {
					Cursor += 1;
				}

				continue;
			}

			if Next == b'*' {
				Cursor = Skip_Block_Comment(Bytes, Cursor);

				continue;
			}
		}

		if Byte == b'"' {
			Cursor = Skip_Quoted(Bytes, Cursor);

			continue;
		}

		if Byte == b'\'' {
			Cursor = Skip_Character(Bytes, Cursor);

			continue;
		}

		if Byte == Opening {
			Depth += 1;
		} else if Byte == Closing {
			Depth -= 1;
		}

		Cursor += 1;
	}

	Cursor
}

fn Skip_Raw_String(Bytes: &[u8], Start: usize) -> Option<usize> {
	let Len = Bytes.len();

	let mut Index = Start;

	if Index < Len && (Bytes[Index] == b'b' || Bytes[Index] == b'c') {
		Index += 1;
	}

	if Index >= Len || Bytes[Index] != b'r' {
		return None;
	}

	Index += 1;

	let mut Hashes = 0usize;

	while Index < Len && Bytes[Index] == b'#' {
		Hashes += 1;

		Index += 1;
	}

	if Index >= Len || Bytes[Index] != b'"' {
		return None;
	}

	Index += 1;

	while Index < Len {
		if Bytes[Index] == b'"' {
			let mut Check = Index + 1;

			let mut Matched = 0usize;

			while Matched < Hashes && Check < Len && Bytes[Check] == b'#' {
				Check += 1;

				Matched += 1;
			}

			if Matched == Hashes {
				return Some(Check);
			}
		}

		Index += 1;
	}

	Some(Len)
}

fn Resolve_Module_Declarations(
	Declarations: &[Module_Declaration],

	Crate_Roots: &BBTreeSet<String>,

	Directory: &Path,
) -> Vec<Resolved_Module_Declaration> {
	let mut Module_Dirs: BBTreeMap<String, String> = BBTreeMap::new();

	for Root in Crate_Roots {
		let Parent = Root
			.rsplit_once('/')
			.map(|(Before, _)| Before.to_string())
			.unwrap_or_default();

		Module_Dirs.insert(Root.clone(), Parent);
	}

	let mut Processed: Vec<bool> = vec![false; Declarations.len()];

	let mut Out: Vec<Resolved_Module_Declaration> = Vec::new();

	let mut Fallback_Added = false;

	loop {
		let mut Changed = false;

		for (Index, Declaration) in Declarations.iter().enumerate() {
			let Some(Child_Dir) =
				Module_Dirs.get(&Declaration.Declaring).cloned()
			else {
				continue;
			};

			let Target = match &Declaration.Path_Attr {
				Some(Path_Value) => {
					let Physical_Parent = Declaration
						.Declaring
						.rsplit_once('/')
						.map(|(Before, _)| Before.to_string())
						.unwrap_or_default();

					let Candidate = Join_Relative(&Physical_Parent, Path_Value);

					Is_File(&Directory.join(&Candidate)).then_some(Candidate)
				},

				None => {
					let mut Found: Option<String> = None;

					for Candidate in [
						Join_Relative(
							&Child_Dir,
							&format!("{}.rs", Declaration.Name),
						),
						Join_Relative(
							&Child_Dir,
							&format!("{}/mod.rs", Declaration.Name),
						),
					] {
						if Is_File(&Directory.join(&Candidate)) {
							Found = Some(Candidate);

							break;
						}
					}

					Found
				},
			};

			let Some(Target) = Target else {
				continue;
			};

			let Target_Child_Dir = match &Declaration.Path_Attr {
				Some(_) => {
					Target
						.rsplit_once('/')
						.map(|(Before, _)| Before.to_string())
						.unwrap_or_default()
				},

				None => Join_Relative(&Child_Dir, &Declaration.Name),
			};

			if !Module_Dirs.contains_key(&Target) {
				Module_Dirs.insert(Target.clone(), Target_Child_Dir);

				Changed = true;
			}

			if !Processed[Index] {
				Processed[Index] = true;

				Out.push(Resolved_Module_Declaration {
					Declaring: Declaration.Declaring.clone(),
					Target,
					Cfg_Test: Declaration.Cfg_Test,
				});
			}
		}

		if Changed {
			continue;
		}

		if !Fallback_Added {
			Fallback_Added = true;

			for Declaration in Declarations {
				if Module_Dirs.contains_key(&Declaration.Declaring) {
					continue;
				}

				let Parent = Declaration
					.Declaring
					.rsplit_once('/')
					.map(|(Before, _)| Before.to_string())
					.unwrap_or_default();

				let File_Name = Declaration
					.Declaring
					.rsplit_once('/')
					.map(|(_, Name)| Name)
					.unwrap_or(Declaration.Declaring.as_str());

				let Dir = match File_Name == "mod.rs" {
					true => Parent,

					false => {
						Declaration
							.Declaring
							.strip_suffix(".rs")
							.unwrap_or(Declaration.Declaring.as_str())
							.to_string()
					},
				};

				Module_Dirs.insert(Declaration.Declaring.clone(), Dir);

				Changed = true;
			}

			if Changed {
				continue;
			}
		}

		break;
	}

	Out
}

fn Collect_Module_Declarations(
	Text: &str,

	Declaring: &str,

	Out: &mut Vec<Module_Declaration>,
) {
	let Bytes = Text.as_bytes();

	let Len = Bytes.len();

	let mut Index = 0usize;

	let mut Pending: Vec<String> = Vec::new();

	while Index < Len {
		let Byte = Bytes[Index];

		if Byte.is_ascii_whitespace() {
			Index += 1;

			continue;
		}

		if let Some(End) = Skip_Raw_String(Bytes, Index) {
			Index = End;

			Pending.clear();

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
				Index = Skip_Block_Comment(Bytes, Index);

				continue;
			}
		}

		if Byte == b'"' {
			Index = Skip_Quoted(Bytes, Index);

			Pending.clear();

			continue;
		}

		if Byte == b'\'' {
			Index = Skip_Character(Bytes, Index);

			Pending.clear();

			continue;
		}

		if Byte == b'#' {
			if Index + 1 < Len && Bytes[Index + 1] == b'!' {
				if Index + 2 < Len && Bytes[Index + 2] == b'[' {
					Index = Skip_Delimited(Bytes, Index + 2, b'[', b']');
				} else {
					Index += 2;
				}

				continue;
			}

			if Index + 1 < Len && Bytes[Index + 1] == b'[' {
				let End = Skip_Delimited(Bytes, Index + 1, b'[', b']');

				if End > Index + 2 && End <= Len {
					Pending.push(Text[Index + 2..End - 1].to_string());
				}

				Index = End;

				continue;
			}

			Index += 1;

			continue;
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let Start = Index;

			Index += 1;

			while Index < Len
				&& (Bytes[Index].is_ascii_alphanumeric()
					|| Bytes[Index] == b'_')
			{
				Index += 1;
			}

			let Identifier = &Text[Start..Index];

			let mut Peek = Index;

			while Peek < Len && Bytes[Peek].is_ascii_whitespace() {
				Peek += 1;
			}

			if Peek < Len && Bytes[Peek] == b'!' {
				let mut Group = Peek + 1;

				while Group < Len && Bytes[Group].is_ascii_whitespace() {
					Group += 1;
				}

				if Group < Len {
					let End = match Bytes[Group] {
						b'{' => Some(Skip_Delimited(Bytes, Group, b'{', b'}')),

						b'(' => Some(Skip_Delimited(Bytes, Group, b'(', b')')),

						b'[' => Some(Skip_Delimited(Bytes, Group, b'[', b']')),

						_ => None,
					};

					if let Some(End) = End {
						Index = End;

						Pending.clear();

						continue;
					}
				}
			}

			match Identifier {
				"pub" | "crate" | "super" | "self" | "unsafe" | "async"
				| "extern" | "default" => {
					if Identifier == "pub" && Peek < Len && Bytes[Peek] == b'('
					{
						Index = Skip_Delimited(Bytes, Peek, b'(', b')');
					}

					continue;
				},

				"mod" => {
					let Name_Start = Peek;

					let mut Cursor = Peek;

					while Cursor < Len
						&& (Bytes[Cursor].is_ascii_alphanumeric()
							|| Bytes[Cursor] == b'_')
					{
						Cursor += 1;
					}

					let Name = &Text[Name_Start..Cursor];

					while Cursor < Len && Bytes[Cursor].is_ascii_whitespace() {
						Cursor += 1;
					}

					if !Name.is_empty() && Cursor < Len && Bytes[Cursor] == b';'
					{
						let Cfg_Test = Pending
							.iter()
							.any(|Attr| Attribute_Is_Cfg_Test(Attr));

						let Path_Attr = Pending
							.iter()
							.find_map(|Attr| Attribute_Path_Value(Attr));

						Out.push(Module_Declaration {
							Declaring: Declaring.to_string(),
							Name: Name.to_string(),
							Path_Attr,
							Cfg_Test,
						});

						Index = Cursor + 1;
					} else if Cursor < Len && Bytes[Cursor] == b'{' {
						Index = Skip_Delimited(Bytes, Cursor, b'{', b'}');
					} else {
						Index = Cursor;
					}

					Pending.clear();

					continue;
				},

				_ => {
					Pending.clear();
				},
			}

			continue;
		}

		Pending.clear();

		Index += 1;
	}
}

fn Collect_Include_Declarations(
	Text: &str,

	Declaring: &str,

	Directory: &Path,

	Test_Ranges: &[(usize, usize)],

	Out: &mut Vec<Include_Declaration>,
) {
	let Bytes = Text.as_bytes();

	let Len = Bytes.len();

	let Parent = Declaring
		.rsplit_once('/')
		.map(|(Before, _)| Before.to_string())
		.unwrap_or_default();

	let mut Index = 0usize;

	let mut Line = 1usize;

	while Index < Len {
		let Byte = Bytes[Index];

		if Byte == b'\n' {
			Line += 1;

			Index += 1;

			continue;
		}

		if Byte.is_ascii_whitespace() {
			Index += 1;

			continue;
		}

		if let Some(End) = Skip_Raw_String(Bytes, Index) {
			Line +=
				Bytes[Index..End].iter().filter(|Each| **Each == b'\n').count();

			Index = End;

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
				let End = Skip_Block_Comment(Bytes, Index);

				Line += Bytes[Index..End]
					.iter()
					.filter(|Each| **Each == b'\n')
					.count();

				Index = End;

				continue;
			}
		}

		if Byte == b'"' {
			let End = Skip_Quoted(Bytes, Index);

			Line +=
				Bytes[Index..End].iter().filter(|Each| **Each == b'\n').count();

			Index = End;

			continue;
		}

		if Byte == b'\'' {
			let End = Skip_Character(Bytes, Index);

			Line +=
				Bytes[Index..End].iter().filter(|Each| **Each == b'\n').count();

			Index = End;

			continue;
		}

		if Byte.is_ascii_alphabetic() || Byte == b'_' {
			let Start = Index;

			Index += 1;

			while Index < Len
				&& (Bytes[Index].is_ascii_alphanumeric()
					|| Bytes[Index] == b'_')
			{
				Index += 1;
			}

			let Identifier = &Text[Start..Index];

			let mut Peek = Index;

			while Peek < Len && Bytes[Peek].is_ascii_whitespace() {
				Peek += 1;
			}

			if Peek < Len && Bytes[Peek] == b'!' {
				let mut Group = Peek + 1;

				while Group < Len && Bytes[Group].is_ascii_whitespace() {
					Group += 1;
				}

				if Group < Len {
					let Delimiter = match Bytes[Group] {
						b'(' => Some((b'(', b')')),

						b'{' => Some((b'{', b'}')),

						b'[' => Some((b'[', b']')),

						_ => None,
					};

					if let Some((Opening, Closing)) = Delimiter {
						let End =
							Skip_Delimited(Bytes, Group, Opening, Closing);

						if Identifier == "include" {
							let mut Cursor = Group + 1;

							while Cursor < Len
								&& Bytes[Cursor].is_ascii_whitespace()
							{
								Cursor += 1;
							}

							if Cursor < Len && Bytes[Cursor] == b'"' {
								let Close = Skip_Quoted(Bytes, Cursor);

								if Close > Cursor + 1 {
									let Candidate =
										Text[Cursor + 1..Close - 1].trim();

									if !Candidate.is_empty() {
										let Target =
											Join_Relative(&Parent, Candidate);

										if Is_File(&Directory.join(&Target)) {
											let Cfg_Test = Test_Ranges
												.iter()
												.any(
												|(Range_Start, Range_End)| {
													Line >= *Range_Start
														&& Line <= *Range_End
												},
											);

											Out.push(Include_Declaration {
												Declaring: Declaring
													.to_string(),
												Target,
												Cfg_Test,
											});
										}
									}
								}
							}
						}

						Line += Bytes[Index..End]
							.iter()
							.filter(|Each| **Each == b'\n')
							.count();

						Index = End;

						continue;
					}
				}
			}

			continue;
		}

		Index += 1;
	}
}

fn Add_Test_Root(Roots: &mut BBTreeSet<String>, File: &str) {
	let Normalized = Normalize_Relative(File);

	if Normalized.is_empty() {
		return;
	}

	if let Some(Stem) = Normalized.strip_suffix(".rs") {
		Roots.insert(format!("{Stem}/"));
	}

	Roots.insert(Normalized);
}

fn Is_Test_Module(Relative: &str, Roots: &BBTreeSet<String>) -> bool {
	Roots.iter().any(|Root| {
		match Root.ends_with('/') {
			true => Relative.starts_with(Root),

			false => Relative == Root,
		}
	}) || ::Boundary::Test_Path::Fn(Relative)
}

fn Is_Build_Path(Relative: &str, Build_Script: Option<&str>) -> bool {
	if let Some(Script) = Build_Script {
		if Relative == Script {
			return true;
		}
	}

	Relative == "build.rs"
		|| Relative.starts_with("Configuration/Build/")
		|| Relative.contains("/Configuration/Build/")
		|| Relative.starts_with("build/")
}

/// Collect `feature = "Name"` references outside comments and strings.
fn Collect_Feature_References(Text: &str, Out: &mut BBTreeSet<String>) {
	let Bytes = Text.as_bytes();

	let Len = Bytes.len();

	let mut Index = 0usize;

	while Index < Len {
		let Byte = Bytes[Index];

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

				while Index < Len {
					if Bytes[Index] == b'*'
						&& Index + 1 < Len
						&& Bytes[Index + 1] == b'/'
					{
						Index += 2;

						break;
					}

					Index += 1;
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

				if Bytes[Index] == b'"' {
					Index += 1;

					break;
				}

				Index += 1;
			}

			continue;
		}

		if Bytes[Index..].starts_with(b"feature") {
			let Before = Index == 0
				|| !(Bytes[Index - 1].is_ascii_alphanumeric()
					|| Bytes[Index - 1] == b'_');

			let mut Cursor = Index + "feature".len();

			let After = Cursor >= Len
				|| !(Bytes[Cursor].is_ascii_alphanumeric()
					|| Bytes[Cursor] == b'_');

			if Before && After {
				while Cursor < Len && Bytes[Cursor].is_ascii_whitespace() {
					Cursor += 1;
				}

				if Cursor < Len && Bytes[Cursor] == b'=' {
					Cursor += 1;

					while Cursor < Len && Bytes[Cursor].is_ascii_whitespace() {
						Cursor += 1;
					}

					if Cursor < Len && Bytes[Cursor] == b'"' {
						let Start = Cursor + 1;

						let mut End = Start;

						while End < Len && Bytes[End] != b'"' {
							End += 1;
						}

						if End < Len && End > Start {
							Out.insert(Text[Start..End].to_string());
						}

						Index = End + 1;

						continue;
					}
				}
			}
		}

		Index += 1;
	}
}

fn Find_Bytes(Haystack: &[u8], Needle: &[u8], From: usize) -> Option<usize> {
	if Needle.is_empty() || From >= Haystack.len() {
		return None;
	}

	Haystack[From..]
		.windows(Needle.len())
		.position(|Window| Window == Needle)
		.map(|Offset| From + Offset)
}

/// The byte offsets of the next `"..."` pair starting at or after `From`.
fn Quoted_After(Text: &str, From: usize) -> Option<(usize, usize)> {
	let Bytes = Text.as_bytes();

	let Open = Find_Bytes(Bytes, b"\"", From)?;

	let Close = Find_Bytes(Bytes, b"\"", Open + 1)?;

	Some((Open, Close))
}

fn Build_Includes(File: &Path, Text: &str) -> Vec<PathBuf> {
	let Parent = File.parent().unwrap_or_else(|| Path::new("."));

	let Bytes = Text.as_bytes();

	let mut Out: Vec<PathBuf> = Vec::new();

	let mut Index = 0usize;

	while let Some(Found) = Find_Bytes(Bytes, b"#[path", Index) {
		let After = Found + "#[path".len();

		match Quoted_After(Text, After) {
			Some((Open, Close)) => {
				let Candidate = Text[Open + 1..Close].trim();

				if !Candidate.is_empty() {
					Out.push(Parent.join(Candidate));
				}

				Index = Close + 1;
			},

			None => Index = After,
		}
	}

	let mut Index = 0usize;

	while let Some(Found) = Find_Bytes(Bytes, b"include!", Index) {
		let After = Found + "include!".len();

		match Quoted_After(Text, After) {
			Some((Open, Close)) => {
				let Between = &Text[After..Open];

				if Between.chars().all(|Each| {
					Each.is_whitespace() || Each == '(' || Each == '{'
				}) {
					let Candidate = Text[Open + 1..Close].trim();

					if !Candidate.is_empty() {
						Out.push(Parent.join(Candidate));
					}

					Index = Close + 1;
				} else {
					Index = After;
				}
			},

			None => Index = After,
		}
	}

	Out
}

fn Visit_File(
	File: &Path,

	Scope: &str,

	Normal: &mut BBTreeSet<String>,

	Test: &mut BBTreeSet<String>,

	Build: &mut BBTreeSet<String>,

	Feature_Refs: &mut BBTreeSet<String>,

	Build_Queue: &mut Vec<(PathBuf, String)>,
) {
	let Ok(Text) = Read_Text(File) else {
		return;
	};

	Collect_Feature_References(&Text, Feature_Refs);

	let Test_Ranges: Vec<(usize, usize)> = match Scope {
		"normal" if Text.contains("cfg(") && Text.contains("test") => {
			crate::Validate::Check::Shared_Framework::Test_Item_Ranges(&Text)
		},

		_ => Vec::new(),
	};

	crate::Validate::Check::Acronym_Naming::Visit_Identifiers(
		&Text,
		false,
		&mut |Identifier, Line| {
			let Target = match Scope {
				"test" => &mut *Test,

				"build" => &mut *Build,

				_ => {
					let In_Test = Test_Ranges
						.iter()
						.any(|(Start, End)| Line >= *Start && Line <= *End);

					match In_Test {
						true => &mut *Test,

						false => &mut *Normal,
					}
				},
			};

			Target.insert(Identifier.to_string());
		},
	);

	if Scope == "build" {
		Build_Queue.push((File.to_path_buf(), Text));
	}
}

fn Collect_Usage(
	Member_Directory: &Path,

	Member: &Member,

	Nested: &[String],
) -> (BBTreeSet<String>, BBTreeSet<String>, BBTreeSet<String>, BBTreeSet<String>)
{
	let mut Normal: BBTreeSet<String> = BBTreeSet::new();

	let mut Test: BBTreeSet<String> = BBTreeSet::new();

	let mut Build: BBTreeSet<String> = BBTreeSet::new();

	let mut Feature_Refs: BBTreeSet<String> = BBTreeSet::new();

	let mut Build_Queue: Vec<(PathBuf, String)> = Vec::new();

	let Walk_Options = Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: Some(Max_Bytes),
	};

	let Build_Script = Member.Build_Script.as_deref();

	let mut Files: Vec<(String, PathBuf)> = Vec::new();

	for File in Walk(Member_Directory, &Walk_Options) {
		let Relative = match File.strip_prefix(Member_Directory) {
			Ok(Relative) => Relative_To(Path::new(""), Relative),

			Err(_) => Relative_To(Member_Directory, &File),
		};

		let Relative = Normalize_Relative(&Relative);

		if Is_Nested_Member_Path(&Relative, Nested) {
			continue;
		}

		Files.push((Relative, File));
	}

	let mut Test_Roots: BBTreeSet<String> = BBTreeSet::new();

	Test_Roots.insert(String::from("Test/"));

	Test_Roots.insert(String::from("tests/"));

	Test_Roots.insert(String::from("Tests/"));

	for Target in &Member.Test_Targets {
		Add_Test_Root(&mut Test_Roots, Target);
	}

	// Each member Rust source is read and parsed independently; collect the
	// module and include declarations concurrently on the shared Maintain pool
	// and fold in walk order below so declaration order matches a sequential
	// pass.
	let File_Scans: Vec<(Vec<Module_Declaration>, Vec<Include_Declaration>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Files, |(Relative, File)| {
			let mut Local_Modules: Vec<Module_Declaration> = Vec::new();

			let mut Local_Includes: Vec<Include_Declaration> = Vec::new();

			if Is_Build_Path(Relative, Build_Script) {
				return Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					(Local_Modules, Local_Includes),
				);
			}

			if let Ok(Text) = Read_Text(File) {
				if !::Boundary::Test_Path::Fn(Relative) {
					Collect_Module_Declarations(
						&Text,
						Relative,
						&mut Local_Modules,
					);
				}

				if Text.contains("include!") {
					let Test_Ranges =
						match Text.contains("cfg(") && Text.contains("test") {
							true => {
								crate::Validate::Check::Shared_Framework::Test_Item_Ranges(
									&Text,
								)
							},

							false => Vec::new(),
						};

					Collect_Include_Declarations(
						&Text,
						Relative,
						Member_Directory,
						&Test_Ranges,
						&mut Local_Includes,
					);
				}
			}

			Ok((Local_Modules, Local_Includes))
		})
		.unwrap_or_else(|_| {
			Files
				.iter()
				.map(|(Relative, File)| {
					let mut Local_Modules: Vec<Module_Declaration> = Vec::new();

					let mut Local_Includes: Vec<Include_Declaration> =
						Vec::new();

					if Is_Build_Path(Relative, Build_Script) {
						return (Local_Modules, Local_Includes);
					}

					if let Ok(Text) = Read_Text(File) {
						if !::Boundary::Test_Path::Fn(Relative) {
							Collect_Module_Declarations(
								&Text,
								Relative,
								&mut Local_Modules,
							);
						}

						if Text.contains("include!") {
							let Test_Ranges = match Text.contains("cfg(")

								&& Text.contains("test")

							{
								true => {
									crate::Validate::Check::Shared_Framework::Test_Item_Ranges(
										&Text,
									)
								},

								false => Vec::new(),
							};

							Collect_Include_Declarations(
								&Text,
								Relative,
								Member_Directory,
								&Test_Ranges,
								&mut Local_Includes,
							);
						}
					}

					(Local_Modules, Local_Includes)
				})
				.collect()
		});

	let mut Raw_Declarations: Vec<Module_Declaration> = Vec::new();

	let mut Include_Declarations: Vec<Include_Declaration> = Vec::new();

	for (Local_Modules, Local_Includes) in File_Scans {
		Raw_Declarations.extend(Local_Modules);

		Include_Declarations.extend(Local_Includes);
	}

	let Declarations = Resolve_Module_Declarations(
		&Raw_Declarations,
		&Member.Crate_Roots,
		Member_Directory,
	);

	for Declaration in &Declarations {
		if Declaration.Cfg_Test {
			Add_Test_Root(&mut Test_Roots, &Declaration.Target);
		}
	}

	for Include in &Include_Declarations {
		if Include.Cfg_Test {
			Add_Test_Root(&mut Test_Roots, &Include.Target);
		}
	}

	loop {
		let mut Changed = false;

		for Declaration in &Declarations {
			if !Is_Test_Module(&Declaration.Declaring, &Test_Roots) {
				continue;
			}

			let Before = Test_Roots.len();

			Add_Test_Root(&mut Test_Roots, &Declaration.Target);

			if Test_Roots.len() != Before {
				Changed = true;
			}
		}

		for Include in &Include_Declarations {
			if !Is_Test_Module(&Include.Declaring, &Test_Roots) {
				continue;
			}

			let Before = Test_Roots.len();

			Add_Test_Root(&mut Test_Roots, &Include.Target);

			if Test_Roots.len() != Before {
				Changed = true;
			}
		}

		if !Changed {
			break;
		}
	}

	for (Relative, File) in &Files {
		let Scope = match Is_Test_Module(Relative, &Test_Roots) {
			true => "test",

			false => {
				match Is_Build_Path(Relative, Build_Script) {
					true => "build",

					false => "normal",
				}
			},
		};

		Visit_File(
			File,
			Scope,
			&mut Normal,
			&mut Test,
			&mut Build,
			&mut Feature_Refs,
			&mut Build_Queue,
		);
	}

	let mut Visited: BBTreeSet<PathBuf> =
		Build_Queue.iter().map(|(File, _)| File.clone()).collect();

	let Member_Canonical = Member_Directory
		.canonicalize()
		.unwrap_or_else(|_| Member_Directory.to_path_buf());

	let mut Position = 0usize;

	while Position < Build_Queue.len() {
		let (File, Text) = Build_Queue[Position].clone();

		Position += 1;

		for Included in Build_Includes(&File, &Text) {
			let Canonical =
				Included.canonicalize().unwrap_or_else(|_| Included.clone());

			if !Canonical.is_file() || !Visited.insert(Canonical.clone()) {
				continue;
			}

			if let Ok(Relative) = Canonical.strip_prefix(&Member_Canonical) {
				let Relative = Normalize_Relative(
					&Relative.to_string_lossy().replace('\\', "/"),
				);

				if Is_Nested_Member_Path(&Relative, Nested) {
					continue;
				}
			}

			if let Ok(Included_Text) = Read_Text(&Canonical) {
				Collect_Feature_References(&Included_Text, &mut Feature_Refs);

				crate::Validate::Check::Acronym_Naming::Visit_Identifiers(
					&Included_Text,
					false,
					&mut |Identifier, _Line| {
						Build.insert(Identifier.to_string());
					},
				);

				Build_Queue.push((Canonical, Included_Text));
			}
		}
	}

	(Normal, Test, Build, Feature_Refs)
}

fn Feature_Referenced_Dep(
	Features: &BBTreeMap<String, Vec<String>>,

	Key: &str,
) -> bool {
	let Direct = format!("dep:{Key}");

	let Slash = format!("{Key}/");

	let Weak = format!("{Key}?/");

	Features.values().any(|Items| {
		Items.iter().any(|Item| {
			*Item == Direct
				|| Item.starts_with(&Slash)
				|| Item.starts_with(&Weak)
		})
	})
}

fn Parse_Member(Root: &Path, Member_Relative: &str) -> Result<Member, String> {
	let Directory = Root.join(Member_Relative);

	let Manifest_Path = Directory.join("Cargo.toml");

	let Text = Read_Text(&Manifest_Path)?;

	let Manifest = TOML::Fn(&Text, &Relative_To(Root, &Manifest_Path))?;

	let Package = Manifest
		.get("package")
		.and_then(|Package| Package.get("name"))
		.and_then(toml::Value::as_str)
		.unwrap_or("")
		.to_string();

	let (Crate_Roots, Test_Targets) = Parse_Target_Paths(&Manifest, &Directory);

	Ok(Member {
		Relative: Member_Relative.to_string(),
		Package,
		Build_Script: Parse_Build_Script(&Manifest, &Directory),
		Dependencies: Parse_Dependencies(&Manifest),
		Features: Feature_Table::Fn(&Manifest),
		Required_Features: Parse_Required_Features(&Manifest),
		Crate_Roots,
		Test_Targets,
	})
}

fn Legacy_Dependency_Owner(Member_Relative: &str, Key: &str) -> bool {
	((Key.starts_with("oxc_")
		|| Key.starts_with("tsrs_")
		|| Key == "lightningcss")
		&& Member_Relative == "Substrate/Syntactic")
		|| ((Key == "hex" || Key == "sha2")
			&& Member_Relative == "Substrate/Hosted")
}

/// Scan the workspace rooted at `Root`.
pub fn Scan(Root: &Path) -> Result<Findings, String> {
	let Manifest_Path = Root.join("Cargo.toml");

	let Text = Read_Text(&Manifest_Path)?;

	let Workspace_Manifest = TOML::Fn(&Text, "Cargo.toml")?;

	let Workspace = Hosted::Workspace::Parse(&Workspace_Manifest)?;

	let Members_List = Workspace.Members;

	let Excluded = Workspace.Excluded;

	let Workspace_Dependencies: BBTreeMap<String, toml::Value> =
		Workspace_Manifest
			.get("workspace")
			.and_then(|Each| Each.get("dependencies"))
			.and_then(toml::Value::as_table)
			.map(|Table| {
				Table
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone()))
					.collect()
			})
			.unwrap_or_default();

	let mut Findings = Findings::default();

	let Active_Members: Vec<String> = Members_List
		.iter()
		.map(|Member_Relative| Member_Relative.replace('\\', "/"))
		.filter(|Normalized| {
			!Hosted::Workspace::Excludes(&Excluded, Normalized)
		})
		.map(|Normalized| Normalize_Relative(&Normalized))
		.collect();

	let mut Parsed: Vec<(
		Member,
		BBTreeSet<String>,
		BBTreeSet<String>,
		BBTreeSet<String>,
		BBTreeSet<String>,
	)> = Vec::new();

	for Normalized in &Active_Members {
		if !Root.join(&Normalized).is_dir() {
			Findings.Workspace_Problems.push(format!(
				"workspace member `{Normalized}` has no directory"
			));

			continue;
		}

		let Member = match Parse_Member(Root, &Normalized) {
			Ok(Member) => Member,

			Err(Error) => {
				Findings
					.Workspace_Problems
					.push(format!("workspace member `{Normalized}`: {Error}"));

				continue;
			},
		};

		let Nested: Vec<String> = Active_Members
			.iter()
			.filter(|Other| {
				*Other != Normalized
					&& Other.starts_with(&format!("{Normalized}/"))
			})
			.map(|Other| Other[Normalized.len() + 1..].to_string())
			.collect();

		let (Normal, Test, Build, Feature_Refs) =
			Collect_Usage(&Root.join(&Normalized), &Member, &Nested);

		Parsed.push((Member, Feature_Refs, Normal, Test, Build));
	}

	let mut Cross_Referenced_Features: BBTreeSet<String> = BBTreeSet::new();

	for (Member, ..) in &Parsed {
		for Items in Member.Features.values() {
			for Item in Items {
				if let Some((_Dep, Feature)) = Item.split_once('/') {
					Cross_Referenced_Features.insert(Feature.to_string());
				}
			}
		}
	}

	let mut Referenced_Workspace: BBTreeSet<String> = BBTreeSet::new();

	for (Member, Feature_Refs, Normal, Test, Build) in &Parsed {
		Findings.Members += 1;

		let Optional_Keys: BBTreeSet<String> = Member
			.Dependencies
			.iter()
			.filter(|Dep| Dep.Kind == "normal" && Dep.Optional)
			.map(|Dep| Dep.Key.clone())
			.collect();

		let All_Keys: BBTreeSet<String> = Member
			.Dependencies
			.iter()
			.filter(|Dep| Dep.Kind != "dev")
			.map(|Dep| Dep.Key.clone())
			.collect();

		let mut Bare_Referenced: BBTreeSet<String> = BBTreeSet::new();

		for (Feature, Items) in &Member.Features {
			for Item in Items {
				if let Some(Dep_Key) = Item.strip_prefix("dep:") {
					if !Optional_Keys.contains(Dep_Key) {
						Findings.Feature_Problems.push(format!(
							"{}: feature `{Feature}` uses `dep:{Dep_Key}` but `{Dep_Key}` is not an optional dependency",

							Member.Relative
						));
					}
				} else if let Some((Dep_Part, _Feature)) = Item.split_once('/')
				{
					let Dep_Key = Dep_Part.trim_end_matches('?');

					if !All_Keys.contains(Dep_Key) {
						Findings.Feature_Problems.push(format!(
							"{}: feature `{Feature}` references `{Item}` but dependency `{Dep_Key}` is not declared",

							Member.Relative
						));
					}
				} else if !Member.Features.contains_key(Item)
					&& !Optional_Keys.contains(Item)
				{
					Findings.Feature_Problems.push(format!(
						"{}: feature `{Feature}` references unknown feature `{Item}`",
						Member.Relative
					));
				} else {
					Bare_Referenced.insert(Item.clone());
				}
			}
		}

		for Required in &Member.Required_Features {
			if !Member.Features.contains_key(Required)
				&& !Optional_Keys.contains(Required)
			{
				Findings.Feature_Problems.push(format!(
					"{}: required-features names unknown feature `{Required}`",
					Member.Relative
				));
			}
		}

		for (Feature, _) in &Member.Features {
			if Feature == "default"
				|| Feature_Refs.contains(Feature)
				|| Member.Required_Features.contains(Feature)
				|| Bare_Referenced.contains(Feature)
				|| Cross_Referenced_Features.contains(Feature)
			{
				continue;
			}

			Findings.Dead_Features.push(format!(
				"{}: feature `{Feature}` is never referenced by source, required-features or another feature",

				Member.Relative
			));
		}

		for Dep in &Member.Dependencies {
			Findings.Dependencies += 1;

			let In_Normal = Normal.contains(&Dep.Identifier);

			let In_Test = Test.contains(&Dep.Identifier);

			let In_Build = Build.contains(&Dep.Identifier);

			let Feature_Referenced =
				Feature_Referenced_Dep(&Member.Features, &Dep.Key);

			match Dep.Kind {
				"normal" => {
					if !In_Normal && !Feature_Referenced {
						if In_Test {
							Findings.Test_Only.push(format!(
								"{}: normal dependency `{}` is referenced only from test scope; move it to [dev-dependencies]",

								Member.Relative, Dep.Key
							));
						} else {
							Findings.Unused.push(format!(
								"{}: unused normal dependency `{}`",
								Member.Relative, Dep.Key
							));
						}
					}
				},

				"dev" => {
					if !In_Test && !Feature_Referenced {
						Findings.Unused.push(format!(
							"{}: unused dev-dependency `{}` (no reference in test scope)",
							Member.Relative, Dep.Key
						));
					}
				},

				"build" => {
					if !In_Build && !Feature_Referenced {
						Findings.Unused.push(format!(
							"{}: unused build-dependency `{}` (no reference in build scope)",
							Member.Relative, Dep.Key
						));
					}
				},

				_ => {},
			}

			if Dep.Workspace {
				Referenced_Workspace.insert(Dep.Key.clone());

				if !Workspace_Dependencies.contains_key(&Dep.Key) {
					Findings.Workspace_Problems.push(format!(
						"{}: dependency `{}` sets workspace = true but has no [workspace.dependencies] entry",

						Member.Relative, Dep.Key
					));
				} else if Dep.Default_Features == Some(false) {
					if Workspace_Dependencies
						.get(&Dep.Key)
						.and_then(toml::Value::as_table)
						.and_then(|Spec| Spec.get("default-features"))
						.and_then(toml::Value::as_bool)
						.unwrap_or(true)
					{
						Findings.Workspace_Problems.push(format!(
							"{}: dependency `{}` sets default-features = false with workspace = true but the workspace entry keeps default features; set it on the workspace entry",

							Member.Relative, Dep.Key
						));
					}
				}
			}

			if Dep.Kind != "dev"
				&& !Legacy_Dependency_Owner(&Member.Relative, &Dep.Key)
				&& (Dep.Key.starts_with("oxc_")
					|| Dep.Key.starts_with("tsrs_")
					|| Dep.Key == "lightningcss"
					|| Dep.Key == "hex"
					|| Dep.Key == "sha2")
			{
				Findings.Legacy_Direct += 1;

				if Findings.Legacy_Samples.len() < 12 {
					Findings.Legacy_Samples.push(format!(
						"{}: {} `{}`",
						Member.Relative, Dep.Kind, Dep.Key
					));
				}
			}
		}
	}

	for Key in Workspace_Dependencies.keys() {
		if !Referenced_Workspace.contains(Key) {
			Findings.Unreferenced_Workspace.push(Key.clone());
		}
	}

	Ok(Findings)
}

fn Baseline_Number(
	Rules: &serde_json::Map<String, serde_json::Value>,

	Name: &str,
) -> f64 {
	match Rules.get(Name) {
		Some(serde_json::Value::Number(Number)) => {
			Number.as_f64().unwrap_or(0.0)
		},

		Some(serde_json::Value::String(Text)) => {
			Text.trim().parse::<f64>().unwrap_or(0.0)
		},

		_ => 0.0,
	}
}

/// Run the dependency-graph checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("dependency-graph");

	let Baseline_Path = Root.join(Baseline_Relative);

	let Findings = match Scan(&Root) {
		Ok(Findings) => Findings,

		Err(Error) => {
			Report.Error("workspace scan", &Error);

			return Report;
		},
	};

	Report.Info(
		"workspace scan",

		&format!(
			"{} member(s), {} dependency declaration(s); {} unused, {} test-only, {} feature problem(s), {} workspace problem(s), {} dead feature(s)",

			Findings.Members,

			Findings.Dependencies,

			Findings.Unused.len(),

			Findings.Test_Only.len(),

			Findings.Feature_Problems.len(),

			Findings.Workspace_Problems.len(),

			Findings.Dead_Features.len()
		),
	);

	if Options.Update_Baseline {
		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only dependency-graph --UpdateBaseline",
			"Note": "Ratchet for non-dev direct oxc_*/tsrs_*/lightningcss/hex/sha2 dependency declarations outside their allowed owners (Syntactic for OXC/tsrs/lightningcss, Hosted for hex/sha2). Lowering the count is progress; re-run --UpdateBaseline to lock it in.",
			"Rules": {
				"legacy_direct_deps": Findings.Legacy_Direct,
			},
			"Schema": 1,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info("baseline updated", Baseline_Relative),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	for Finding in &Findings.Unused {
		Report.Warn("unused dependency", Finding);
	}

	for Finding in &Findings.Test_Only {
		Report.Warn("test-only leakage", Finding);
	}

	for Finding in &Findings.Feature_Problems {
		Report.Warn("feature integrity", Finding);
	}

	for Finding in &Findings.Workspace_Problems {
		Report.Warn("workspace consistency", Finding);
	}

	for Finding in &Findings.Dead_Features {
		Report.Warn("dead feature", Finding);
	}

	if !Findings.Unreferenced_Workspace.is_empty() {
		Report.Info(
			"unreferenced workspace dependencies",
			&format!(
				"{} entr(ies): {}",
				Findings.Unreferenced_Workspace.len(),
				Sample(&Findings.Unreferenced_Workspace, 12)
			),
		);
	}

	if Findings.Unused.is_empty()
		&& Findings.Test_Only.is_empty()
		&& Findings.Feature_Problems.is_empty()
		&& Findings.Workspace_Problems.is_empty()
		&& Findings.Dead_Features.is_empty()
	{
		Report.Pass(
			"dependency graph",
			"every dependency, feature and workspace reference resolved",
		);
	}

	let mut Rules: Option<serde_json::Map<String, serde_json::Value>> = None;

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				Rules = Some(
					Value
						.get("Rules")
						.and_then(serde_json::Value::as_object)
						.cloned()
						.unwrap_or_default(),
				);
			},

			Err(Error) => Report.Error("parse ratchet baseline", &Error),
		}
	} else {
		Report.Warn(
			"ratchet baseline",

			&format!(
				"{Baseline_Relative} is missing; run `Maintain Validate --Only dependency-graph --UpdateBaseline`"
			),
		);
	}

	if let Some(Rules) = Rules {
		let Allowed = Baseline_Number(&Rules, "legacy_direct_deps");

		let Count = Findings.Legacy_Direct as f64;

		if Count > Allowed {
			Report.Warn(
				"ratchet legacy_direct_deps regressed",

				&format!(
					"{} > baseline {Allowed} (+{}); route toolkit dependencies through Syntactic/Hosted; samples: {}",

					Findings.Legacy_Direct,

					Count - Allowed,

					Sample(&Findings.Legacy_Samples, 12)
				),
			);
		} else if Count < Allowed {
			Report.Info(
				"ratchet legacy_direct_deps",

				&format!(
					"debt reduced: {} < baseline {Allowed}; run --UpdateBaseline to lock it in",

					Findings.Legacy_Direct
				),
			);
		} else {
			Report.Pass(
				&format!(
					"ratchet legacy_direct_deps unchanged ({})",
					Findings.Legacy_Direct
				),
				"",
			);
		}
	}

	Report
}
