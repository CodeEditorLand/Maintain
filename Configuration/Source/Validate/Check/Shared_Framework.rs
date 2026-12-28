//! # Validate::Check::Shared_Framework: cross-repository regression checks
//!
//! ## Contract
//!
//! - Hard rules (always fail):
//!   - `.fcd` is not reintroduced anywhere in authored trees;
//!   - the `PartZIndex` payload rewrite stays disabled in `Payload_Table.rs`,
//!     and built Sky/Rest assets never contain `data-land-part-zindex`;
//!   - generated artifacts under `.config/land/generated` carry no TODO/FIXME/
//!     PLACEHOLDER/todo!/unimplemented! markers;
//!   - every authored JSON manifest (package/tsconfig/turbo/tauri/DTO/gen
//!     schema) parses as strict JSON;
//!   - no Substrate crate depends on an Element crate (layering).
//! - Ratchet rules (fail when the count rises above the checked-in baseline):
//!   - `lock_unwrap`: `.lock()/.read()/.write()` followed by
//!     `.unwrap()/.expect()` in production Rust outside tests;
//!   - `ignored_io_write`: `let _ =
//!     std::fs::{write,rename,create_dir_all,copy}` in production Rust outside
//!     tests;
//!   - `empty_object_fallback`: `unwrap_or_else(|_| "{}")`;
//!   - `reqwest_client_new`: `reqwest::Client::new()` (no timeout configured);
//!   - `chars_next_unwrap`: `.chars().next().unwrap()`;
//!   - `to_string_pretty_fallback`: pretty JSON serialization falling back to
//!     `{}`.
//!   - `hex_outside_hosted`: direct `hex::encode`/`hex::decode` calls outside
//!     `Hosted::Hex` (the baseline is the one canonical `hex::encode` inside
//!     `Hosted::Hex::Fn`);
//!   - `local_record_escape_codec`: local `Escape`/`Unescape` backslash record
//!     codec definitions (the baseline is `Hosted::Escape::Record::Unescape`);
//!   - `local_wildcard_backtracking`: local `(mut Star, mut Mark)` wildcard
//!     backtracking loops (the baseline is the three `Hosted::Glob` matchers).
//! - Baseline update (only after reviewing the reduction): `Maintain Validate
//!   --Only shared-framework --UpdateBaseline`; the baseline lives at
//!   `Element/Maintain/Configuration/Validate/Baseline/shared-framework.json`.
//! - `MUST` read Cargo manifests with the `toml` crate, manifests with
//!   `serde_json`, the `Disabled` list with `syn`, and JSON manifests with
//!   `serde_json` (mechanism: `Parse::TOML`, `Read_JSON`,
//!   `Parse::Extract_Named_Const_Strings`).
//! - `MUST NOT` write unless `Options.Update_Baseline` is true.
//!
//! ## Limits
//!
//! - The ratchet patterns are line-oriented Rust `regex` scans over production
//!   Rust: test files, items carrying `#[cfg(test)]` (parsed with `syn` for
//!   their line ranges), comment lines and this validator's own source are
//!   skipped so test assertions, doc snippets and the pattern table never count
//!   as production debt.
//! - The `.fcd` scan covers the authored trees (`Element`, `Substrate`,
//!   `Container`, `Script`, `Documentation`, `Model`, `Require`, `.config`,
//!   `.github`, `.vscode`, `.cargo`) plus the top-level authored files, while
//!   skipping build output, vendored dependencies and generated rustdoc. It
//!   excludes only the validator's own sources/tests and the validator
//!   reference doc, because they intentionally name the forbidden extension.
//! - Generated artifacts are scanned for placeholders with Rust `regex` because
//!   generated files are not all Rust/TS; the marker vocabulary is the shared
//!   one.
//! - Defensive-coding helpers (`Hosted::Poison::Recover::Fn`,
//!   `Hosted::File::WriteAtomic::Fn`, `Hosted::Text::Next_Char::Fn`) are the
//!   intended replacements; these ratchets only keep the debt moving down.

use quote::ToTokens as _;
use syn::spanned::Spanned as _;

use crate::Validate::{
	Options,
	Parse,
	Report,
	Repository::{
		Is_Directory,
		Is_File,
		List_Directory,
		Read_JSON,
		Read_Text,
		Relative_To,
		Sample,
		Walk,
		Walk_Options,
		Write_JSON,
	},
};

/// Relative path of the ratchet baseline.
pub const Baseline_Relative:&str =
	"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json";

/// Production anti-pattern ratchets (single-line regexes).
pub const Ratchet_Rules:&[(&str, &str, &str)] = &[
	(
		"lock_unwrap",
		r"\.(lock|read|write)\(\)\s*\.(unwrap|expect)\(",
		"use Hosted::Poison::Recover::Fn with unwrap_or_else",
	),
	(
		"ignored_io_write",
		r"let _ = (std::)?fs::(write|rename|create_dir_all|copy)",
		"propagate or log required IO; use Hosted::File::WriteAtomic::Fn",
	),
	(
		"empty_object_fallback",
		r#"unwrap_or_else\(\|_\| "\{\}"\)"#,
		"do not replace a serialization failure with {} before persistence",
	),
	(
		"reqwest_client_new",
		r"reqwest::Client::new\(\)",
		"build the client with an explicit timeout",
	),
	(
		"chars_next_unwrap",
		r"\.chars\(\)\.next\(\)\.unwrap\(\)",
		"use Hosted::Text::Next_Char::Fn for a checked UTF-8 advance",
	),
	(
		"to_string_pretty_fallback",
		r#"to_string_pretty.*unwrap_or_else\(\|_\| "\{\}"\)"#,
		"do not write {} when pretty serialization fails",
	),
	(
		"hex_outside_hosted",
		r"hex::(encode|decode)\(",
		"use Hosted::Hex::Fn or Hosted::Hex::Decode::{Fn,Strict}; only Hosted::Hex owns the hex crate call",
	),
	(
		"local_record_escape_codec",
		r"fn (Escape|Unescape)\(\s*Value\s*:\s*&str\s*\)\s*->\s*(String|Option<String>)",
		"use Hosted::Escape::Record::{Fn,Unescape}; only the Hosted record codec owns backslash record escaping",
	),
	(
		"local_wildcard_backtracking",
		r"let \(mut Star, mut Mark\)",
		"use Hosted::Glob::{Match,Match_Escaped,Match_Segments}; only Hosted::Glob owns wildcard backtracking",
	),
];

/// Production Rust roots scanned by the ratchets.
const Rust_Roots:&[&str] = &["Element", "Substrate", "Container"];

/// Directories never scanned as production Rust.
const Rust_Ignore_Dirs:&[&str] = &[
	"Target",
	"node_modules",
	".git",
	"Test",
	"Tests",
	"tests",
	"Generated",
	"dist",
	"Documentation",
	"fixtures",
	".turbo",
	".astro",
	"coverage",
];

fn Is_Test_File(Name:&str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	Lower == "test.rs"
		|| Lower == "tests.rs"
		|| Lower.ends_with("_test.rs")
		|| Lower.ends_with("_tests.rs")
		|| Lower.ends_with(".test.rs")
		|| Lower.ends_with(".tests.rs")
		|| Lower.ends_with("-test.rs")
		|| Lower.ends_with("-tests.rs")
}

/// The validator's own source names every ratchet pattern in its docs and
/// regex table; it is not production debt and never counts.
const Ratchet_Allowed_Paths:&[&str] = &[
	"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",
];

/// Attributes of one syn item variant.
fn Item_Attrs(Item:&syn::Item) -> &[syn::Attribute] {
	match Item {
		syn::Item::Const(Each) => &Each.attrs,

		syn::Item::Enum(Each) => &Each.attrs,

		syn::Item::ExternCrate(Each) => &Each.attrs,

		syn::Item::Fn(Each) => &Each.attrs,

		syn::Item::ForeignMod(Each) => &Each.attrs,

		syn::Item::Impl(Each) => &Each.attrs,

		syn::Item::Macro(Each) => &Each.attrs,

		syn::Item::Mod(Each) => &Each.attrs,

		syn::Item::Static(Each) => &Each.attrs,

		syn::Item::Struct(Each) => &Each.attrs,

		syn::Item::Trait(Each) => &Each.attrs,

		syn::Item::TraitAlias(Each) => &Each.attrs,

		syn::Item::Type(Each) => &Each.attrs,

		syn::Item::Union(Each) => &Each.attrs,

		syn::Item::Use(Each) => &Each.attrs,

		_ => &[],
	}
}

/// Whether an attribute is `#[cfg(test)]` (or an `all(...)` that requires it).
fn Is_Cfg_Test(Attr:&syn::Attribute) -> bool {
	let Tokens = Attr.meta.to_token_stream().to_string().replace(' ', "");

	Tokens == "cfg(test)"
		|| (Tokens.starts_with("cfg(all(") && Tokens.contains("test"))
}

/// 1-based inclusive line ranges of items carrying `#[cfg(test)]` in `Text`.
///
/// Shared with `Port_Channel_Literals` so every production ratchet excludes
/// inline test items the same way.
pub(crate) fn Test_Item_Ranges(Text:&str) -> Vec<(usize, usize)> {
	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	struct Collect<'a> {
		Ranges:&'a mut Vec<(usize, usize)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Collect<'_> {
		fn visit_item(&mut self, Item:&'ast syn::Item) {
			let Attrs = Item_Attrs(Item);

			if Attrs.iter().any(Is_Cfg_Test) {
				let Start = Attrs
					.iter()
					.map(|Attr| Attr.span().start().line)
					.min()
					.unwrap_or_else(|| Item.span().start().line);

				let End = Item.span().end().line;

				self.Ranges.push((Start, End));

				return;
			}

			syn::visit::visit_item(self, Item);
		}
	}

	let mut Ranges:Vec<(usize, usize)> = Vec::new();

	{
		let mut Visitor = Collect { Ranges:&mut Ranges };

		syn::visit::Visit::visit_file(&mut Visitor, &File);
	}

	Ranges
}

fn Find_Fcd(Text:&str) -> Option<usize> {
	for (Index, _) in Text.match_indices(".fcd") {
		let Next = Text.as_bytes().get(Index + 4).copied();

		let Boundary = match Next {
			None => true,

			Some(Byte) => !(Byte.is_ascii_alphanumeric() || Byte == b'_'),
		};

		if Boundary {
			return Some(Index);
		}
	}

	None
}

/// Authored roots scanned for the forbidden legacy data-folder literal.
const Fcd_Roots:&[&str] = &[
	"Element",
	"Substrate",
	"Container",
	"Script",
	"Documentation",
	"Model",
	"Require",
	".config",
	".github",
	".vscode",
	".cargo",
];

/// Directories never descended into by the `.fcd` scan.
const Fcd_Ignore_Dirs:&[&str] = &[
	"Target",
	"node_modules",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
	".ruff_cache",
	".vitest-cache",
	"doc",
];

/// Authored paths allowed to name the forbidden literal: the validator's own
/// sources/tests and the Maintain validator reference doc that describes the
/// guard.
const Fcd_Allowed_Prefixes:&[&str] = &[
	"Element/Maintain/Configuration/Source/Validate/",
	"Element/Maintain/Test/Validate",
	"Element/Maintain/Documentation/Rust/Validate.md",
];

fn Scan_Fcd_File(
	Root:&std::path::Path,

	File:&std::path::Path,

	Hits:&mut Vec<String>,
) {
	let Relative = Relative_To(Root, File);

	if Fcd_Allowed_Prefixes.iter().any(|Prefix| Relative.starts_with(Prefix)) {
		return;
	}

	let Ok(Text) = Read_Text(File) else {
		return;
	};

	if Text.contains('\0') {
		return;
	}

	if let Some(Index) = Find_Fcd(&Text) {
		Hits.push(format!(
			"{Relative}:{}",
			crate::Validate::Repository::Line_At(&Text, Index)
		));
	}
}

/// Collect every authored `.fcd` reference under `Root`, as `path:line`.
///
/// Scans the authored trees in `Fcd_Roots` plus the top-level files
/// (manifests, env files, README, ...) while skipping build output, vendored
/// dependencies and generated rustdoc. The validator's own sources/tests and
/// its reference doc are the only allowed mentions.
pub fn Fcd_Hits(Root:&std::path::Path) -> Vec<String> {
	let mut Hits:Vec<String> = Vec::new();

	let Walk_Options = Walk_Options {
		Extensions:None,

		Ignore_Dirs:Fcd_Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:Some(2 * 1024 * 1024),
	};

	for Directory in Fcd_Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		for File in Walk(&Start, &Walk_Options) {
			Scan_Fcd_File(Root, &File, &mut Hits);
		}
	}

	for (Name, Is_Dir, Is_File) in List_Directory(Root) {
		if Is_Dir || !Is_File {
			continue;
		}

		let File = Root.join(&Name);

		let Small = std::fs::metadata(&File)
			.map(|Metadata| Metadata.len() <= 2 * 1024 * 1024)
			.unwrap_or(false);

		if Small {
			Scan_Fcd_File(Root, &File, &mut Hits);
		}
	}

	Hits.sort();

	Hits
}

/// Collect the authored JSON manifests that must parse as strict JSON.
fn Collect_JSON_Manifests(Root:&std::path::Path) -> Vec<std::path::PathBuf> {
	let mut Paths:std::collections::BTreeSet<std::path::PathBuf> =
		std::collections::BTreeSet::new();

	let mut Add = |Path:std::path::PathBuf| {
		if Is_File(&Path) {
			Paths.insert(Path);
		}
	};

	for Name in ["package.json", "tsconfig.json", "jsconfig.json", "turbo.json"]
	{
		Add(Root.join(Name));
	}

	let Element_Directory = Root.join("Element");

	if Is_Directory(&Element_Directory) {
		for (Name, Is_Dir, _) in List_Directory(&Element_Directory) {
			if !Is_Dir {
				continue;
			}

			for File in [
				"package.json",
				"tsconfig.json",
				"tsconfig.check.json",
				"jsconfig.json",
			] {
				Add(Element_Directory.join(&Name).join(File));
			}
		}
	}

	let Mountain = Root.join("Element/Mountain");

	for Name in [
		"tauri.conf.json",
		"tauri.conf.prod.json",
		"tauri.microsoftstore.conf.json",
	] {
		Add(Mountain.join(Name));
	}

	for Directory in
		[Mountain.join("capabilities"), Mountain.join("gen/schemas")]
	{
		if !Is_Directory(&Directory) {
			continue;
		}

		for (Name, _, Is_File_Entry) in List_Directory(&Directory) {
			if Is_File_Entry && Name.ends_with(".json") {
				Add(Directory.join(Name));
			}
		}
	}

	Add(Mountain.join("Configuration/DTO.json"));

	Add(Root.join("Element/Common/Configuration/DTO.json"));

	Paths.into_iter().collect()
}

fn Show_Count(Value:&serde_json::Value) -> String {
	match Value {
		serde_json::Value::Number(Number) => {
			match Number.as_i64() {
				Some(Whole) => Whole.to_string(),

				None => Number.to_string(),
			}
		},

		Other => Other.to_string(),
	}
}

/// Run the shared-framework checks; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("shared-framework");

	let Baseline_Path = Root.join(Baseline_Relative);

	// ---- 1. .fcd reintroduction (hard zero) --------------------------------

	let Legacy_Hits = Fcd_Hits(&Root);

	if Legacy_Hits.is_empty() {
		Report.Pass("no .fcd reference was reintroduced in authored trees", "");
	} else {
		for Hit in Legacy_Hits.iter().take(20) {
			Report.Error(".fcd reintroduced", Hit);
		}
	}

	// ---- 2. PartZIndex stays disabled --------------------------------------

	let Payload_Table = Root.join(
		"Element/Rest/Configuration/Source/Rewrite/Shapes/Payload/Table/Payload_Table.rs",
	);

	if !Is_File(&Payload_Table) {
		Report.Error(
			"read Payload_Table.rs",
			&format!("{} is missing", Relative_To(&Root, &Payload_Table)),
		);
	} else {
		let Text = Read_Text(&Payload_Table).unwrap_or_default();

		let Disabled = Parse::Extract_Named_Const_Strings(&Text, "Disabled");

		let (Present, Detail) = match &Disabled {
			Ok(Some(List)) => {
				(
					List.iter().any(|Each| Each == "PartZIndex"),
					format!("Disabled = [{}]", List.join(", ")),
				)
			},

			Ok(None) => (false, String::from("Disabled const not found")),

			Err(Error) => (false, format!("parse Payload_Table.rs: {Error}")),
		};

		Report.Check(
			"PartZIndex remains in the disabled payload rewrite list",
			Present,
			&Detail,
		);
	}

	let Built_Roots = [
		Root.join("Element/Sky/Target/Static"),
		Root.join("Element/Rest/Target/Static"),
	];

	let mut Built_Scanned:usize = 0;

	let mut Built_Hits:Vec<String> = Vec::new();

	for Directory in &Built_Roots {
		if !Is_Directory(Directory) {
			continue;
		}

		let Walk_Options = Walk_Options {
			Extensions:Some(&[".js", ".mjs", ".html", ".css"]),

			Ignore_Dirs:&["node_modules", "Target"],

			Ignore_File:None,

			Max_Bytes:Some(30 * 1024 * 1024),
		};

		for File in Walk(Directory, &Walk_Options) {
			Built_Scanned += 1;

			let Ok(Text) = Read_Text(&File) else {
				continue;
			};

			if Text.contains("data-land-part-zindex") {
				Built_Hits.push(Relative_To(&Root, &File));
			}
		}
	}

	if Built_Scanned == 0 {
		Report.Info(
			"built asset marker scan",
			"no Sky/Rest Static build output present; skipped",
		);
	} else if Built_Hits.is_empty() {
		Report.Pass(
			&format!(
				"no data-land-part-zindex marker in {Built_Scanned} built asset(s)"
			),
			"",
		);
	} else {
		for Hit in &Built_Hits {
			Report
				.Error("disabled PartZIndex marker reached built output", Hit);
		}
	}

	// ---- 3. Generated artifacts carry no placeholders ----------------------

	let mut Placeholder_Hits:Vec<String> = Vec::new();

	let Generated_Directory =
		Root.join(Common::Profile::Layout::Build::GeneratedDirectory::Const);

	let Generated_Walk_Options = Walk_Options {
		Extensions:None,

		Ignore_Dirs:&[],

		Ignore_File:None,

		Max_Bytes:None,
	};

	let Placeholder_Regex = Hosted::Regex::Compile::Fn(
		r"\b(?:TODO|FIXME|PLACEHOLDER|unimplemented!|todo!)\b",
	)
	.ok();

	for File in Walk(&Generated_Directory, &Generated_Walk_Options) {
		let Ok(Text) = Read_Text(&File) else {
			continue;
		};

		if let Some(Regex) = &Placeholder_Regex {
			if let Some(Found) = Regex.find(&Text) {
				Placeholder_Hits.push(format!(
					"{}: {}",
					Relative_To(&Root, &File),
					Found.as_str()
				));
			}
		}
	}

	if Placeholder_Hits.is_empty() {
		Report.Pass("generated artifacts contain no placeholder markers", "");
	} else {
		for Hit in &Placeholder_Hits {
			Report.Error("placeholder in generated artifact", Hit);
		}
	}

	// ---- 4. Authored JSON manifests parse ----------------------------------

	let Manifest_Paths = Collect_JSON_Manifests(&Root);

	let mut Manifest_Errors:Vec<String> = Vec::new();

	for Path in &Manifest_Paths {
		if let Err(Error) = Read_JSON(Path) {
			Manifest_Errors
				.push(format!("{}: {Error}", Relative_To(&Root, Path)));
		}
	}

	if Manifest_Errors.is_empty() {
		Report.Pass(
			&format!(
				"all {} authored JSON manifest(s) parse",
				Manifest_Paths.len()
			),
			"",
		);
	} else {
		for Error in &Manifest_Errors {
			Report.Error("invalid JSON manifest", Error);
		}
	}

	// ---- 5. Layering: Substrate crates never depend on Element crates ------

	let mut Element_Names:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	let Root_Cargo_Path = Root.join("Cargo.toml");

	if Is_File(&Root_Cargo_Path) {
		match Read_Text(&Root_Cargo_Path)
			.and_then(|Text| Parse::TOML(&Text, "Cargo.toml"))
		{
			Ok(Root_Cargo) => {
				if let Some(Dependencies) = Root_Cargo
					.get("workspace")
					.and_then(|Workspace| Workspace.get("dependencies"))
					.and_then(toml::Value::as_table)
				{
					for (Key, Spec) in Dependencies {
						if Spec
							.get("path")
							.and_then(toml::Value::as_str)
							.is_some_and(|Path| Path.starts_with("Element/"))
						{
							Element_Names.insert(Key.clone());

							if let Some(Package) = Spec
								.get("package")
								.and_then(toml::Value::as_str)
							{
								Element_Names.insert(Package.to_string());
							}
						}
					}
				}
			},

			Err(Error) => Report.Error("parse Cargo.toml for layering", &Error),
		}
	}

	let mut Layering_Violations:Vec<String> = Vec::new();

	for Crate in ["Substrate"] {
		let Directory = Root.join(Crate);

		if !Is_Directory(&Directory) {
			continue;
		}

		let Ignore_Cargo = |Name:&str| Name != "Cargo.toml";

		let Walk_Options = Walk_Options {
			Extensions:Some(&["Cargo.toml"]),

			Ignore_Dirs:&[
				"Target",
				"node_modules",
				"Test",
				"Tests",
				"Generated",
			],

			Ignore_File:Some(&Ignore_Cargo),

			Max_Bytes:None,
		};

		let Manifests:std::collections::BTreeSet<std::path::PathBuf> =
			Walk(&Directory, &Walk_Options).into_iter().collect();

		for Manifest_Path in Manifests {
			if !Is_File(&Manifest_Path) {
				continue;
			}

			let Ok(Text) = Read_Text(&Manifest_Path) else {
				continue;
			};

			let Manifest =
				match Parse::TOML(&Text, &Relative_To(&Root, &Manifest_Path)) {
					Ok(Value) => Value,

					Err(Error) => {
						Report.Error("parse Cargo.toml for layering", &Error);

						continue;
					},
				};

			let mut Tables:Vec<&toml::Value> = Vec::new();

			for Key in
				["dependencies", "build-dependencies", "dev-dependencies"]
			{
				if let Some(Table) = Manifest.get(Key) {
					Tables.push(Table);
				}
			}

			if let Some(Targets) =
				Manifest.get("target").and_then(toml::Value::as_table)
			{
				for Target in Targets.values() {
					if !Target.is_table() {
						continue;
					}

					for Key in [
						"dependencies",
						"build-dependencies",
						"dev-dependencies",
					] {
						if let Some(Table) = Target.get(Key) {
							Tables.push(Table);
						}
					}
				}
			}

			for Table in Tables {
				let Some(Table) = Table.as_table() else {
					continue;
				};

				for (Key, Spec) in Table {
					let Path_Spec =
						Spec.get("path").and_then(toml::Value::as_str);

					let Path_Is_Element = Path_Spec
						.map(|Path| {
							Path.starts_with("Element/")
								|| Path.contains("/Element/")
						})
						.unwrap_or(false);

					if Path_Is_Element || Element_Names.contains(Key) {
						Layering_Violations.push(format!(
							"{} depends on Element crate '{Key}'{}",
							Relative_To(&Root, &Manifest_Path),
							Path_Spec
								.map(|Path| format!(" ({Path})"))
								.unwrap_or_default()
						));
					}
				}
			}
		}
	}

	if Layering_Violations.is_empty() {
		Report.Pass("no Substrate crate depends on an Element crate", "");
	} else {
		for Violation in &Layering_Violations {
			Report.Error("Substrate -> Element dependency", Violation);
		}
	}

	// ---- 6. Production anti-pattern ratchets -------------------------------

	let mut Counts:std::collections::BTreeMap<&str, usize> =
		Ratchet_Rules.iter().map(|(ID, ..)| (*ID, 0usize)).collect();

	let mut Samples:std::collections::BTreeMap<&str, Vec<String>> =
		Ratchet_Rules.iter().map(|(ID, ..)| (*ID, Vec::new())).collect();

	let Rules:Vec<(&str, regex::Regex, &str)> = Ratchet_Rules
		.iter()
		.filter_map(|(ID, Pattern, Why)| {
			Hosted::Regex::Compile::Fn(Pattern)
				.ok()
				.map(|Regex| (*ID, Regex, *Why))
		})
		.collect();

	let mut Rust_Files_Scanned:usize = 0;

	let Ignore_Rust = |Name:&str| Is_Test_File(Name);

	for Directory in Rust_Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		let Walk_Options = Walk_Options {
			Extensions:Some(&[".rs"]),

			Ignore_Dirs:Rust_Ignore_Dirs,

			Ignore_File:Some(&Ignore_Rust),

			Max_Bytes:None,
		};

		for File in Walk(&Start, &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Ratchet_Allowed_Paths.contains(&Relative.as_str()) {
				continue;
			}

			let Ok(Text) = Read_Text(&File) else {
				continue;
			};

			Rust_Files_Scanned += 1;

			let Test_Ranges = Test_Item_Ranges(&Text);

			for (Index, Line) in Text.lines().enumerate() {
				let Number = Index + 1;

				if Line.trim_start().starts_with("//") {
					continue;
				}

				if Test_Ranges
					.iter()
					.any(|(Start, End)| Number >= *Start && Number <= *End)
				{
					continue;
				}

				for (ID, Regex, _) in &Rules {
					let Matches = Regex.find_iter(Line).count();

					if Matches == 0 {
						continue;
					}

					if let Some(Count) = Counts.get_mut(ID) {
						*Count += Matches;
					}

					if let Some(Samples) = Samples.get_mut(ID) {
						if Samples.len() < 5 {
							Samples.push(format!("{}:{}", Relative, Index + 1));
						}
					}
				}
			}
		}
	}

	Report.Info(
		"rust scan",
		&format!("{Rust_Files_Scanned} production Rust file(s) scanned"),
	);

	if Options.Update_Baseline {
		let mut Rule_Counts = serde_json::Map::new();

		for (ID, ..) in Ratchet_Rules {
			Rule_Counts.insert(
				(*ID).to_string(),
				serde_json::json!(Counts.get(ID).copied().unwrap_or(0)),
			);
		}

		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only shared-framework --UpdateBaseline",
			"Note": "Per-rule occurrence counts for production Rust outside tests. Lowering a count is progress; re-run --UpdateBaseline to lock it in.",
			"Rules": Rule_Counts,
			"Schema": 1,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info("baseline updated", Baseline_Relative),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	let mut Baseline:Option<serde_json::Map<String, serde_json::Value>> = None;

	if Is_File(&Baseline_Path) {
		match Read_JSON(&Baseline_Path) {
			Ok(Value) => {
				Baseline = Some(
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
				"{Baseline_Relative} is missing; run --UpdateBaseline to create it"
			),
		);
	}

	for (ID, _, Why) in Ratchet_Rules {
		let Count = Counts.get(ID).copied().unwrap_or(0);

		let Allowed:Option<f64> = match &Baseline {
			Some(Rules) => {
				Some(
					Rules
						.get(*ID)
						.map(|Value| {
							match Value {
								serde_json::Value::Number(Number) => {
									Number.as_f64().unwrap_or(0.0)
								},

								serde_json::Value::String(Text) => {
									Text.trim().parse::<f64>().unwrap_or(0.0)
								},

								_ => 0.0,
							}
						})
						.unwrap_or(0.0),
				)
			},

			None => None,
		};

		let Some(Allowed) = Allowed else {
			Report.Warn(
				&format!("ratchet {ID}"),
				&format!("{Count} occurrence(s); no baseline ({Why})"),
			);

			continue;
		};

		if Count as f64 > Allowed {
			let Samples = Samples.get(ID).cloned().unwrap_or_default();

			Report.Error(
				&format!("ratchet {ID} regressed"),
				&format!(
					"{Count} occurrence(s) > baseline {Allowed} (+{}); {Why}; samples: {}",
					Count as f64 - Allowed,
					Sample(&Samples, 8)
				),
			);
		} else if (Count as f64) < Allowed {
			Report.Info(
				&format!("ratchet {ID}"),

				&format!(
					"debt reduced: {Count} < baseline {Allowed}; run --UpdateBaseline to lock it in"
				),
			);
		} else {
			Report.Pass(&format!("ratchet {ID} unchanged ({Count})"), "");
		}
	}

	Report
}
