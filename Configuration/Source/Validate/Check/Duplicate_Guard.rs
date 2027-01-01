//! # Validate::Check::Duplicate_Guard: fail when a test target redefines a shared TestSupport guard or fixture helper
//!
//! ## Contract
//!
//! - Scans every crate `Test` tree under `Element` and `Substrate` (a `Test`
//!   directory beside a crate root at any depth, including Water subcrates and
//!   leaf crates; `Source`/`Configuration` inline test directories are skipped)
//!   and reports an `Error` for every local redefinition that a shared
//!   TestSupport owner already provides:
//!   `Environment_Guard`/`Root_Environment_Guard`,
//!   `Capture_Guard`/`Stage_Capture_Guard`, `static SERIAL`/`fn Serial(`/ `fn
//!   Serial_Guard(`, `static CAPTURED`, `fn Last_Stage(`/ `fn Clear_Captured(`,
//!   single-field `struct Temp`/`struct Scratch` RAII wrappers with `impl
//!   Drop`, and local `Write`/`Write_File`/`Write_Fixture` helpers whose body
//!   calls `fs::write` instead of `TestSupport::Scratch::Write::Fn`.
//! - Also scans every Maintain leaf crate `Element/Maintain/<Leaf>/Source` tree
//!   (excluding the Maintain root `Configuration`): guard/RAII/write-helper
//!   redefinitions and `std::env::temp_dir`/`static SERIAL` are refused inside
//!   inline test files (`Tests.rs`/`Test.rs`, any `Test`/`Tests` directory
//!   segment below `Source` case-insensitively, or a file resolved from an
//!   external `#[cfg(test)] mod Name;` / `#[path = "..."] mod Name;` test
//!   module, an external `mod Name;` inside a test file or test region, or a
//!   literal `include!("...")` inside a test file or test region) and items
//!   marked `#[cfg(test)]`, `#[test]` or `#[tokio::test]` (modules, functions,
//!   structs, impls, static/const/type/use declarations, attribute-decorated,
//!   `pub` items and same-line attribute + item forms); production Source sites
//!   remain allowed.
//! - Reports `no-duplicate-test-guards` for those redefinitions and
//!   `no-ad-hoc-test-scratch-roots` for `std::env::temp_dir` use in every
//!   scanned crate Test tree (all 44 current Element/Substrate Test trees,
//!   including Water subcrates and leaf crates) and inline Maintain leaf tests.
//! - Shared TestSupport owners are the fix: `TestSupport::{Environment,
//!   Serial}`, `TestSupport::Scratch::{Dir, File, Clean, Temp, Write}` and
//!   (with the optional Hosted feature) `TestSupport::Stage::Capture`.
//!
//! ## Limits
//!
//! - Heuristic line scan of Test trees only; inline unit tests under
//!   `Configuration/Source/**/Test` are out of scope, and a differently named
//!   local helper is not reported. Inline test-item detection tracks brace
//!   depth across lines and ignores braces inside ordinary strings, raw
//!   strings, character literals and comments, but does not parse full Rust
//!   syntax (for example macro-generated items, `include!` inside test files
//!   and regions is resolved, but non-literal or generated includes are not).

/// Report local redefinitions of shared TestSupport guards and fixture helpers.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("duplicate-guard");

	let mut Guards: Vec<String> = Vec::new();

	let mut Scratch_Roots: Vec<String> = Vec::new();

	for Tree in Test_Trees(&Root) {
		let mut Files = Vec::new();

		Rust_Files(&Tree, &mut Files);

		Files.sort();

		for File in Files {
			let Relative = Relative_To(&Root, &File);

			let Text = match Read_Text(&File) {
				Ok(Text) => Text,

				Err(Why) => {
					Out.Check("readable", false, &Why);

					continue;
				},
			};

			let Lines: Vec<&str> = Text.lines().collect();

			for (Index, Line) in Lines.iter().enumerate() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty()
					|| Trimmed.starts_with("//")
					|| Trimmed.starts_with('"')
					|| Trimmed.contains(".contains(\"")
				{
					continue;
				}

				if Is_Duplicate_Guard(Trimmed) {
					Guards
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				} else if Is_Write_Helper(Trimmed, &Lines, Index) {
					Guards
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				}

				if Trimmed.contains("std::env::temp_dir") {
					Scratch_Roots
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				}
			}
		}
	}

	for Source in Maintain_Leaf_Sources(&Root) {
		let mut Files = Vec::new();

		Rust_Files(&Source, &mut Files);

		Files.sort();

		let External_Tests = External_Test_Files(&Files);

		for File in Files {
			let Relative = Relative_To(&Root, &File);

			let Text = match Read_Text(&File) {
				Ok(Text) => Text,

				Err(Why) => {
					Out.Check("readable", false, &Why);

					continue;
				},
			};

			let Name =
				File.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

			let Whole_File_Test = Name.eq_ignore_ascii_case("Tests.rs")
				|| Name.eq_ignore_ascii_case("Test.rs")
				|| Has_Test_Segment(&Relative)
				|| External_Tests.contains(&File);

			let Lines: Vec<&str> = Text.lines().collect();

			let mut In_Test = false;

			let mut In_Single = false;

			let mut Pending_Test = false;

			let mut Opened = false;

			let mut Braces = Brace_Scan::New();

			for (Index, Line) in Lines.iter().enumerate() {
				let Trimmed = Line.trim();

				let Was_Test = In_Test || In_Single;

				let mut Line_Test = false;

				let mut Item = Trimmed;

				if let Some(Rest) = Strip_Test_Attribute(Trimmed) {
					if Rest.is_empty() || Rest.starts_with("//") {
						Pending_Test = true;

						continue;
					}

					Item = Rest;

					Pending_Test = true;
				}

				if Pending_Test && !Item.is_empty() && !Item.starts_with("//") {
					if Item.starts_with("#[") {
						// Attributes such as #[path = "..."] or #[tokio::test]
						// may sit between the test attribute and the item.
					} else {
						let Kind = Classify_Test_Item(Item);

						if Kind == "block" {
							Line_Test = true;

							if In_Test && Opened {
								Braces.Scan(Item);

								if Braces.Depth <= 0 {
									In_Test = false;
								}
							} else if Item.contains('{') {
								Braces = Brace_Scan::New();

								Braces.Scan(Item);

								Opened = true;

								In_Test = Braces.Depth > 0;
							} else if !Item.ends_with(';') {
								Braces = Brace_Scan::New();

								Opened = false;

								In_Test = true;
							}
						} else if Kind == "single" {
							Line_Test = true;

							if !In_Test {
								In_Single = !Item.contains(';');
							}
						}

						Pending_Test = false;
					}
				} else if In_Test {
					if !Opened {
						if Item.contains('{') {
							Braces = Brace_Scan::New();

							Braces.Scan(Item);

							Opened = true;

							if Braces.Depth <= 0 {
								In_Test = false;
							}
						}
					} else {
						Braces.Scan(Item);

						if Braces.Depth <= 0 {
							In_Test = false;
						}
					}
				} else if In_Single {
					if Item.contains(';') {
						In_Single = false;
					}
				}

				if Trimmed.is_empty()
					|| Trimmed.starts_with("//")
					|| Trimmed.starts_with('"')
					|| Trimmed.contains(".contains(\"")
				{
					continue;
				}

				let Test_Line = Whole_File_Test
					|| Was_Test
					|| In_Test
					|| In_Single
					|| Line_Test;

				if Test_Line && Is_Duplicate_Guard(Item) {
					Guards
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				} else if Test_Line && Is_Write_Helper(Item, &Lines, Index) {
					Guards
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				}

				if Test_Line && Item.contains("std::env::temp_dir") {
					Scratch_Roots
						.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				}
			}
		}
	}

	Guards.sort();

	Scratch_Roots.sort();

	if Guards.is_empty() {
		Out.Check(
			"no-duplicate-test-guards",

			true,

			"no local environment/serial/capture/temp/write guard redefinitions in Test trees",
		);
	} else {
		for Each in &Guards {
			Out.Check(
				"no-duplicate-test-guards",

				false,

				&format!(
					"{Each}: use TestSupport owners (Environment/Serial/Stage::Capture/Scratch::Temp/Scratch::Write)"
				),
			);
		}
	}

	if Scratch_Roots.is_empty() {
		Out.Check(
			"no-ad-hoc-test-scratch-roots",
			true,
			"no ad-hoc std::env::temp_dir scratch roots in crate Test trees",
		);
	} else {
		for Each in &Scratch_Roots {
			Out.Check(
				"no-ad-hoc-test-scratch-roots",
				false,
				&format!("{Each}: use TestSupport::Scratch::Dir/File/Temp"),
			);
		}
	}

	Out
}

/// Every crate `Test` tree under `Element` and `Substrate` at any crate depth.
fn Test_Trees(Root: &Path) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	for Parent in ["Element", "Substrate"] {
		Collect_Test_Trees(&Root.join(Parent), &mut Out);
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Collect crate-root `Test` directories below `Directory`, skipping inline
/// `Source`/`Configuration` unit-test trees and build/vendor directories.
fn Collect_Test_Trees(Directory: &Path, Out: &mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if !Path.is_dir() {
			continue;
		}

		let Name =
			Path.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

		if Name == "Test" {
			Out.push(Path);

			continue;
		}

		if matches!(
			Name,
			"Source"
				| "Configuration"
				| "Documentation"
				| "Generated"
				| "generated"
				| "Target"
				| "target"
				| "node_modules"
				| "dist"
				| "vendor"
				| "Vendor"
				| ".git"
				| "coverage"
				| ".turbo"
				| ".astro"
		) {
			continue;
		}

		Collect_Test_Trees(&Path, Out);
	}
}

/// Collect every `.rs` file below one crate `Test` tree without workspace
/// exclusions, so excluded crates (for example `Element/Water`) are still
/// audited.
fn Rust_Files(Directory: &Path, Out: &mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			let Name =
				Path.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

			if Ignore_Directories.contains(&Name) {
				continue;
			}

			Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|Value| Value.to_str())
			== Some("rs")
		{
			Out.push(Path);
		}
	}
}

/// Source trees of the Maintain leaf crates (excluding the Maintain root).
fn Maintain_Leaf_Sources(Root: &Path) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	let Ok(Entries) = std::fs::read_dir(Root.join("Element").join("Maintain"))
	else {
		return Out;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if !Path.is_dir() {
			continue;
		}

		let Name =
			Path.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

		if Name == "Configuration" || Name == "Test" {
			continue;
		}

		let Source = Path.join("Source");

		if Source.is_dir() {
			Out.push(Source);
		}
	}

	Out.sort();

	Out
}

/// Whether `Relative` contains a `Test` or `Tests` directory segment below
/// `Source`.
fn Has_Test_Segment(Relative: &str) -> bool {
	Relative.split('/').any(|Segment| {
		Segment.eq_ignore_ascii_case("Test")
			|| Segment.eq_ignore_ascii_case("Tests")
	})
}

/// Strip one leading test attribute from a trimmed line and return the rest.
fn Strip_Test_Attribute(Line: &str) -> Option<&str> {
	for Prefix in ["#[cfg(test)]", "#[test]"] {
		if let Some(Rest) = Line.strip_prefix(Prefix) {
			return Some(Rest.trim_start());
		}
	}

	if Line.starts_with("#[tokio::test") {
		if let Some(End) = Line.find(']') {
			return Some(Line[End + 1..].trim_start());
		}
	}

	None
}

/// Resolve files declared as external test modules through
/// `#[cfg(test)] mod Name;` or `#[cfg(test)] #[path = "..."] mod Name;`.
fn External_Test_Files(Files: &[PathBuf]) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	let mut Candidates: Vec<PathBuf> = Vec::new();

	for File in Files {
		let Ok(Text) = Read_Text(File) else {
			continue;
		};

		if Text.contains("include!(")
			|| Whole_Test_Path(File)
			|| ((Text.contains("#[cfg(test)]")
				|| Text.contains("#[test]")
				|| Text.contains("#[tokio::test"))
				&& Text.contains("mod "))
		{
			Candidates.push(File.clone());
		}

		let mut Pending_Test = false;

		let mut Pending_Path: Option<String> = None;

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			let mut Item = Trimmed;

			if let Some(Rest) = Strip_Test_Attribute(Trimmed) {
				if Rest.is_empty() || Rest.starts_with("//") {
					Pending_Test = true;

					Pending_Path = None;

					continue;
				}

				Item = Rest;

				Pending_Test = true;
			}

			if !Pending_Test || Item.is_empty() || Item.starts_with("//") {
				continue;
			}

			if Item.starts_with("#[") {
				if let Some(Path) = Attribute_Path(Item) {
					Pending_Path = Some(Path);
				}

				continue;
			}

			if let Some(Name) = External_Module_Name(Item) {
				if let Some(Parent) = File.parent() {
					if let Some(Path) = Pending_Path.take() {
						Out.push(Parent.join(Path));
					} else {
						Out.push(Parent.join(format!("{Name}.rs")));

						Out.push(Parent.join(Name).join("mod.rs"));
					}
				}
			}

			Pending_Test = false;

			Pending_Path = None;
		}
	}

	for _ in 0..8 {
		let mut Added = false;

		for File in Files {
			let Whole = Whole_Test_Path(File) || Out.contains(File);

			if !Whole && !Candidates.contains(File) {
				continue;
			}

			if Scan_Test_Targets(File, Whole, &mut Out) {
				Added = true;
			}
		}

		if !Added {
			break;
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Whether a leaf Source path is a whole-file test by filename or Test/Tests
/// segment.
fn Whole_Test_Path(File: &Path) -> bool {
	let Name = File.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

	if Name.eq_ignore_ascii_case("Tests.rs")
		|| Name.eq_ignore_ascii_case("Test.rs")
	{
		return true;
	}

	File.components().any(|Each| {
		if let std::path::Component::Normal(Part) = Each {
			let Text = Part.to_string_lossy();

			Text.eq_ignore_ascii_case("Test")
				|| Text.eq_ignore_ascii_case("Tests")
		} else {
			false
		}
	})
}

/// Scan one known test file for literal `include!("...")` targets and external
/// `mod Name;` targets and append them to `Out`. Returns whether a new target
/// was appended.
fn Scan_Test_Targets(File: &Path, Whole: bool, Out: &mut Vec<PathBuf>) -> bool {
	let Ok(Text) = Read_Text(File) else {
		return false;
	};

	let Some(Parent) = File.parent() else {
		return false;
	};

	let mut Added = false;

	if Whole {
		let mut Pending_Path: Option<String> = None;

		for Line in Text.lines() {
			let Trimmed = Line.trim();

			if let Some(Path) = Attribute_Path(Trimmed) {
				Pending_Path = Some(Path);

				continue;
			}

			if let Some(Path) = Include_Path(Trimmed) {
				let Target = Parent.join(Path);

				if !Out.contains(&Target) {
					Out.push(Target);

					Added = true;
				}
			}

			if let Some(Name) = External_Module_Name(Trimmed) {
				let Targets = match Pending_Path.take() {
					Some(Path) => vec![Parent.join(Path)],

					None => {
						vec![
							Parent.join(format!("{Name}.rs")),
							Parent.join(Name).join("mod.rs"),
						]
					},
				};

				for Target in Targets {
					if !Out.contains(&Target) {
						Out.push(Target);

						Added = true;
					}
				}
			} else if !Trimmed.starts_with("#[") && !Trimmed.is_empty() {
				Pending_Path = None;
			}
		}

		return Added;
	}

	let mut In_Test = false;

	let mut In_Single = false;

	let mut Pending_Test = false;

	let mut Opened = false;

	let mut Braces = Brace_Scan::New();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Was_Test = In_Test || In_Single;

		let mut Line_Test = false;

		let mut Item = Trimmed;

		if let Some(Rest) = Strip_Test_Attribute(Trimmed) {
			if Rest.is_empty() || Rest.starts_with("//") {
				Pending_Test = true;

				continue;
			}

			Item = Rest;

			Pending_Test = true;
		}

		if Pending_Test && !Item.is_empty() && !Item.starts_with("//") {
			if Item.starts_with("#[") {
				// Nested attributes keep pending test state.
			} else {
				let Kind = Classify_Test_Item(Item);

				if Kind == "block" {
					Line_Test = true;

					if In_Test && Opened {
						Braces.Scan(Item);

						if Braces.Depth <= 0 {
							In_Test = false;
						}
					} else if Item.contains('{') {
						Braces = Brace_Scan::New();

						Braces.Scan(Item);

						Opened = true;

						In_Test = Braces.Depth > 0;
					} else if !Item.ends_with(';') {
						Braces = Brace_Scan::New();

						Opened = false;

						In_Test = true;
					}
				} else if Kind == "single" {
					Line_Test = true;

					if !In_Test {
						In_Single = !Item.contains(';');
					}
				}

				Pending_Test = false;
			}
		} else if In_Test {
			if !Opened {
				if Item.contains('{') {
					Braces = Brace_Scan::New();

					Braces.Scan(Item);

					Opened = true;

					if Braces.Depth <= 0 {
						In_Test = false;
					}
				}
			} else {
				Braces.Scan(Item);

				if Braces.Depth <= 0 {
					In_Test = false;
				}
			}
		} else if In_Single {
			if Item.contains(';') {
				In_Single = false;
			}
		}

		if Trimmed.is_empty()
			|| Trimmed.starts_with("//")
			|| Trimmed.starts_with('"')
			|| Trimmed.contains(".contains(\"")
		{
			continue;
		}

		let Test_Line = Was_Test || In_Test || In_Single || Line_Test;

		if Test_Line {
			if let Some(Path) = Include_Path(Item) {
				let Target = Parent.join(Path);

				if !Out.contains(&Target) {
					Out.push(Target);

					Added = true;
				}
			}

			if let Some(Name) = External_Module_Name(Item) {
				for Target in [
					Parent.join(format!("{Name}.rs")),
					Parent.join(Name).join("mod.rs"),
				] {
					if !Out.contains(&Target) {
						Out.push(Target);

						Added = true;
					}
				}
			}
		}
	}

	Added
}

/// Extract the literal path from an `include!("...")` line.
fn Include_Path(Line: &str) -> Option<String> {
	let Start = Line.find("include!(\"")? + "include!(\"".len();

	let Rest = &Line[Start..];

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
}

/// Extract the path value from a `#[path = "..."]` attribute line.
fn Attribute_Path(Line: &str) -> Option<String> {
	let Rest = Line.strip_prefix("#[path")?;

	let Equal = Rest.find('=')?;

	let After = Rest[Equal + 1..].trim_start();

	let After = After.strip_prefix('"')?;

	let End = After.find('"')?;

	Some(After[..End].to_string())
}

/// Extract the module name from an external `mod Name;` declaration line.
fn External_Module_Name(Line: &str) -> Option<&str> {
	let mut Rest = Line;

	if Rest.starts_with("pub(") {
		let End = Rest.find(')')?;

		Rest = Rest[End + 1..].trim_start();
	} else if let Some(After) = Rest.strip_prefix("pub ") {
		Rest = After.trim_start();
	}

	let After = Rest.strip_prefix("mod ")?;

	let Name = After.strip_suffix(';')?.trim();

	if Name.is_empty()
		|| Name.contains('{')
		|| Name.chars().any(|Each| Each.is_whitespace())
	{
		return None;
	}

	Some(Name)
}

/// Incremental brace counter for one inline test item. Braces inside ordinary
/// strings, raw strings, character literals and comments are ignored.
struct Brace_Scan {
	Depth: i32,

	In_String: bool,

	Escaped: bool,

	Raw_Hashes: Option<usize>,

	Comment_Depth: usize,
}

impl Brace_Scan {
	fn New() -> Self {
		Self {
			Depth: 0,

			In_String: false,

			Escaped: false,

			Raw_Hashes: None,

			Comment_Depth: 0,
		}
	}

	fn Scan(&mut self, Line: &str) {
		let Chars: Vec<char> = Line.chars().collect();

		let mut Index = 0usize;

		self.Escaped = false;

		while Index < Chars.len() {
			let Current = Chars[Index];

			if let Some(Hashes) = self.Raw_Hashes {
				if Current == '"' {
					let mut Matches = true;

					for Offset in 1..=Hashes {
						if Index + Offset >= Chars.len()
							|| Chars[Index + Offset] != '#'
						{
							Matches = false;

							break;
						}
					}

					if Matches {
						self.Raw_Hashes = None;

						Index += Hashes + 1;

						continue;
					}
				}

				Index += 1;

				continue;
			}

			if self.Comment_Depth > 0 {
				if Current == '/'
					&& Index + 1 < Chars.len()
					&& Chars[Index + 1] == '*'
				{
					self.Comment_Depth += 1;

					Index += 2;

					continue;
				}

				if Current == '*'
					&& Index + 1 < Chars.len()
					&& Chars[Index + 1] == '/'
				{
					self.Comment_Depth -= 1;

					Index += 2;

					continue;
				}

				Index += 1;

				continue;
			}

			if self.In_String {
				if self.Escaped {
					self.Escaped = false;
				} else if Current == '\\' {
					self.Escaped = true;
				} else if Current == '"' {
					self.In_String = false;
				}

				Index += 1;

				continue;
			}

			if Current == '/'
				&& Index + 1 < Chars.len()
				&& Chars[Index + 1] == '/'
			{
				break;
			}

			if Current == '/'
				&& Index + 1 < Chars.len()
				&& Chars[Index + 1] == '*'
			{
				self.Comment_Depth = 1;

				Index += 2;

				continue;
			}

			if Current == '"' {
				self.In_String = true;

				self.Escaped = false;

				Index += 1;

				continue;
			}

			if Current == 'r' {
				let mut Hashes = 0usize;

				let mut Look = Index + 1;

				while Look < Chars.len() && Chars[Look] == '#' {
					Hashes += 1;

					Look += 1;
				}

				if Look < Chars.len() && Chars[Look] == '"' {
					self.Raw_Hashes = Some(Hashes);

					Index = Look + 1;

					continue;
				}
			}

			if Current == '\'' {
				if Index + 2 < Chars.len()
					&& Chars[Index + 1] != '\\'
					&& Chars[Index + 2] == '\''
				{
					Index += 3;

					continue;
				}

				if Index + 1 < Chars.len() && Chars[Index + 1] == '\\' {
					let mut Look = Index + 2;

					while Look < Chars.len()
						&& Look <= Index + 10
						&& Chars[Look] != '\''
					{
						Look += 1;
					}

					if Look < Chars.len() && Chars[Look] == '\'' {
						Index = Look + 1;

						continue;
					}
				}
			}

			if Current == '{' {
				self.Depth += 1;
			} else if Current == '}' {
				self.Depth -= 1;
			}

			Index += 1;
		}
	}
}

/// Classify one trimmed item line that follows a test attribute: `block` for
/// braced items, `single` for semicolon-terminated declarations and `external`
/// for `mod X;` declarations.
fn Classify_Test_Item(Line: &str) -> &'static str {
	let mut Rest = Line;

	for _ in 0..8 {
		if Rest.starts_with("pub(") {
			if let Some(End) = Rest.find(')') {
				Rest = Rest[End + 1..].trim_start();

				continue;
			}

			break;
		}

		let mut Stripped = false;

		for Prefix in ["pub ", "async ", "unsafe ", "default "] {
			if let Some(After) = Rest.strip_prefix(Prefix) {
				Rest = After.trim_start();

				Stripped = true;

				break;
			}
		}

		if Stripped {
			continue;
		}

		if let Some(After) = Rest.strip_prefix("extern ") {
			Rest = After.trim_start();

			if Rest.starts_with('"') {
				if let Some(End) = Rest[1..].find('"') {
					Rest = Rest[End + 2..].trim_start();
				}
			}

			continue;
		}

		if let Some(After) = Rest.strip_prefix("const ") {
			if After.starts_with("fn ") {
				Rest = After;

				continue;
			}
		}

		break;
	}

	if Rest.starts_with("mod ") {
		if Line.ends_with(';') {
			return "external";
		}

		return "block";
	}

	if Rest.starts_with("fn ")
		|| Rest.starts_with("struct ")
		|| Rest.starts_with("enum ")
		|| Rest.starts_with("union ")
		|| Rest.starts_with("impl ")
		|| Rest.starts_with("impl<")
		|| Rest.starts_with("trait ")
		|| Rest.starts_with("macro_rules!")
	{
		return "block";
	}

	if Rest.starts_with("static ")
		|| Rest.starts_with("const ")
		|| Rest.starts_with("type ")
		|| Rest.starts_with("use ")
	{
		return "single";
	}

	"none"
}

/// Whether one trimmed line declares a guard or RAII wrapper that a shared
/// TestSupport owner replaces.
fn Is_Duplicate_Guard(Line: &str) -> bool {
	Line.starts_with("struct Environment_Guard {")
		|| Line.starts_with("struct Root_Environment_Guard {")
		|| Line.starts_with("struct Capture_Guard {")
		|| Line.starts_with("struct Stage_Capture_Guard {")
		|| Line.starts_with("static CAPTURED:")
		|| Line.starts_with("static SERIAL:")
		|| Line.starts_with("fn Serial(")
		|| Line.starts_with("fn Serial_Guard(")
		|| Line.starts_with("fn Last_Stage(")
		|| Line.starts_with("fn Clear_Captured(")
		|| Line == "struct Temp {"
		|| Line == "struct Scratch {"
		|| Line.starts_with("impl Drop for Temp {")
		|| Line.starts_with("impl Drop for Scratch {")
}

/// Whether one trimmed line declares a local write helper that duplicates
/// `TestSupport::Scratch::Write::Fn` instead of delegating to it.
fn Is_Write_Helper(Line: &str, Lines: &[&str], Index: usize) -> bool {
	let Signature = [
		"fn Write(",
		"pub fn Write(",
		"fn Write_File(",
		"pub fn Write_File(",
		"fn Write_Fixture(",
		"pub fn Write_Fixture(",
	]
	.iter()
	.any(|Prefix| Line.starts_with(*Prefix));

	if !Signature {
		return false;
	}

	let End = (Index + 12).min(Lines.len());

	let Body = Lines[Index..End].join("\n");

	Body.contains("fs::write(")
		&& !Body.contains("TestSupport::Scratch::Write::Fn")
}

/// Directory names never scanned inside Test trees.
const Ignore_Directories: &[&str] = &[
	"node_modules",
	"Target",
	"target",
	"dist",
	"vendor",
	"Vendor",
	".git",
	"coverage",
];

use std::path::{Path, PathBuf};

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To},
};
