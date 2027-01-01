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
//!   - `direct_fs_write`: direct `fs::write` calls outside `Hosted::File`;
//!   - `raw_regex_compile`: direct `Regex::new` outside `Hosted::Regex`;
//!   - `ambient_clock`: ambient `Instant::now()`/`SystemTime::now()` outside
//!     `Hosted::Time` and the process owners;
//!   - `epoch_conversion`: `duration_since(UNIX_EPOCH)` conversions outside
//!     `Hosted::Time` and `Hosted::File`;
//!   - `default_hasher`: `DefaultHasher::new()` outside the allowlisted
//!     persisted/external ID sites (the digest owner itself is not allowlisted;
//!     it uses `Hosted::Digest::Fnv64`/`Stream`/`Bytes`);
//!   - `local_atomic_write`: local `Write_Atomic`/`Write_Atomic_Bytes` helper
//!     definitions outside `Hosted::File`;
//!   - `raw_ts_clock`: TypeScript `Date.now()`, `performance.now()` and
//!     zero-argument `new Date()` outside `Common::Clock`;
//!   - `raw_ts_timer`: TypeScript `setTimeout`/`setInterval` outside
//!     `Common::Clock` and the Wind timer proxy.
//! - The baseline is removal-only: a count above its allowance is an `Error`,
//!   and `--UpdateBaseline` only lowers or preserves existing allowances; it
//!   refuses to raise a count or add an unmeasured allowance.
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
//!   Rust and TypeScript/JavaScript. Rust scans `Element`, `Substrate` and
//!   `TelemetryStack` (root Cargo workspace excludes are skipped); TypeScript
//!   scans `Element/Sky/Source`, `Element/Cocoon/Source`, `Element/Wind/Source`
//!   and `Element/Common/TypeScript`. Test files, items carrying `#[cfg(test)]`
//!   (parsed with `syn` for their line ranges), generated output, test-harness
//!   and vendored trees, comment lines and this validator's own source are
//!   skipped so test assertions, doc snippets and the pattern table never count
//!   as production debt. Per-rule `Allowed_Paths` allowlists name the
//!   Hosted/Common owners and legitimate exceptions: persisted or external ID
//!   hashing, the Wind timer proxy and Hosted process monotonic deadlines.
//! - The `.fcd` scan covers the authored trees (`Element`, `Substrate`,
//!   `TelemetryStack`, `Script`, `Documentation`, `Model`, `Require`,
//!   `.config`, `.github`, `.vscode`, `.cargo`) plus the top-level authored
//!   files, while skipping build output, vendored dependencies and generated
//!   rustdoc. It excludes only the validator's own sources/tests and the
//!   validator reference doc, because they intentionally name the forbidden
//!   extension.
//! - Generated artifacts are scanned for placeholders with Rust `regex` because
//!   generated files are not all Rust/TS; the marker vocabulary is the shared
//!   one.
//! - Defensive-coding helpers (`Hosted::Poison::Recover::Fn`,
//!   `Hosted::File::WriteAtomic::Fn`, `Hosted::Text::Next_Char::Fn`) are the
//!   intended replacements; these ratchets only keep the debt moving down.

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::ToTokens as _;
use syn::spanned::Spanned as _;
use ::ValidateModel::{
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
pub const Baseline_Relative: &str =
	"Element/Maintain/Configuration/Validate/Baseline/shared-framework.json";

/// Language scanned by one ratchet rule.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Ratchet_Language {
	/// Production Rust under `Element`, `Substrate` and `TelemetryStack`.
	Rust,

	/// Production TypeScript/JavaScript under the shared TypeScript roots.
	TypeScript,
}

/// One production anti-pattern ratchet (single-line regex).
pub struct Ratchet_Rule {
	/// Stable rule ID used as the baseline key and in report rows.
	pub ID: &'static str,

	/// Single-line regex pattern.
	pub Pattern: &'static str,

	/// Replacement owner or policy named in the failure detail.
	pub Why: &'static str,

	/// Language whose production files are scanned.
	pub Language: Ratchet_Language,

	/// Repository-relative owner files or directory prefixes (ending in `/`)
	/// that legitimately contain the pattern.
	pub Allowed_Paths: &'static [&'static str],
}

/// Hosted file owner: the only production code that calls `fs::write` directly.
const Hosted_File_Allowed_Paths: &[&str] = &["Substrate/Hosted/Source/File/"];

/// Hosted regex owner: the only production code that calls `Regex::new`.
const Hosted_Regex_Allowed_Paths: &[&str] = &["Substrate/Hosted/Source/Regex/"];

/// Hosted time and process owners: ambient clocks are owned here, and process
/// supervision uses monotonic deadlines directly.
const Hosted_Time_And_Process_Allowed_Paths: &[&str] = &[
	"Substrate/Hosted/Source/Time/",
	"Substrate/Hosted/Source/Process/",
	"Substrate/Hosted/Source/Platform/Process.rs",
	"Substrate/Hosted/Source/Platform/Process/",
];

/// Hosted time and file owners: epoch conversion is owned here.
const Hosted_Time_And_File_Allowed_Paths: &[&str] =
	&["Substrate/Hosted/Source/Time/", "Substrate/Hosted/Source/File/"];

/// Persisted or external ID sites that keep `DefaultHasher` because their value
/// is an external contract or already persisted identifier. The digest owner is
/// deliberately not allowlisted: it uses `Hosted::Digest::Fnv64`,
/// `Stream` and `Bytes`.
const Default_Hasher_Allowed_Paths: &[&str] = &[
	"Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/Environment/Methods/Identity/MachineID.rs",
	"Element/Mountain/Configuration/Source/ApplicationState/State/ApplicationState/GetWorkSpaceIdentifier.rs",
	"Element/Mountain/Configuration/Source/ApplicationState/State/WorkspaceState/WorkSpaceDelta/WorkspaceWire.rs",
	"Element/Mountain/Configuration/Source/Environment/Core/EnvironmentProvider.rs",
	"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Methods/Documents/GetEncodedLanguageIDImpl.rs",
	"Element/Mountain/Configuration/Source/IPC/WindAdvancedSync/Operations/ApplyDocumentChange/ContentHash.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Workspaces/WorkSpacesRouter.rs",
];

/// Common clock owner: the only production TypeScript code that reads ambient
/// clocks or schedules host timers directly.
const Common_Clock_Allowed_Paths: &[&str] =
	&["Element/Common/TypeScript/Function/Clock.ts"];

/// Common clock plus the Wind timer proxy owner.
const TypeScript_Timer_Allowed_Paths: &[&str] = &[
	"Element/Common/TypeScript/Function/Clock.ts",
	"Element/Wind/Source/Shim/AsyncProxy.ts",
];

/// Test-harness trees that live under production `Source` directories but are
/// not product code; they are excluded from every Rust ratchet.
const Test_Harness_Allowed_Paths: &[&str] = &[
	"Element/Mountain/Configuration/Source/IPC/ReactorConformance/",
	"Element/Mountain/Lower/Configuration/Source/TrackTest/",
	"Substrate/Constructive/Source/Requirement/Requirements_Test/",
];

/// Production anti-pattern ratchets (single-line regexes).
pub const Ratchet_Rules: &[Ratchet_Rule] = &[
	Ratchet_Rule {
		ID: "lock_unwrap",

		Pattern: r"\.(lock|read|write)\(\)\s*\.(unwrap|expect)\(",

		Why: "use Hosted::Poison::Recover::Fn with unwrap_or_else",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "ignored_io_write",

		Pattern: r"let _ = (std::)?fs::(write|rename|create_dir_all|copy)",

		Why: "propagate or log required IO; use Hosted::File::WriteAtomic::Fn",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "empty_object_fallback",

		Pattern: r#"unwrap_or_else\(\|_\| "\{\}"\)"#,

		Why: "do not replace a serialization failure with {} before persistence",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "reqwest_client_new",

		Pattern: r"reqwest::Client::new\(\)",

		Why: "build the client with an explicit timeout",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "chars_next_unwrap",

		Pattern: r"\.chars\(\)\.next\(\)\.unwrap\(\)",

		Why: "use Hosted::Text::Next_Char::Fn for a checked UTF-8 advance",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "to_string_pretty_fallback",

		Pattern: r#"to_string_pretty.*unwrap_or_else\(\|_\| "\{\}"\)"#,

		Why: "do not write {} when pretty serialization fails",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "hex_outside_hosted",

		Pattern: r"hex::(encode|decode)\(",

		Why: "use Hosted::Hex::Fn or Hosted::Hex::Decode::{Fn,Strict}; only Hosted::Hex owns the hex crate call",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "local_record_escape_codec",

		Pattern: r"fn (Escape|Unescape)\(\s*Value\s*:\s*&str\s*\)\s*->\s*(String|Option<String>)",

		Why: "use Hosted::Escape::Record::{Fn,Unescape}; only the Hosted record codec owns backslash record escaping",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "local_wildcard_backtracking",

		Pattern: r"let \(mut Star, mut Mark\)",

		Why: "use Hosted::Glob::{Match,Match_Escaped,Match_Segments}; only Hosted::Glob owns wildcard backtracking",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: &[],
	},
	Ratchet_Rule {
		ID: "direct_fs_write",

		Pattern: r"\bfs::write\s*\(",

		Why: "use Hosted::File::{WriteAtomic,WriteAtomicBytes,WriteChanged,WriteChangedBytes}; only Hosted::File owns file writes",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Hosted_File_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "raw_regex_compile",

		Pattern: r"\bRegex::new\s*\(",

		Why: "use Hosted::Regex::{Compile::Fn,Cache::Fn}; only Hosted::Regex owns regex compilation",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Hosted_Regex_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "ambient_clock",

		Pattern: r"\b(?:Instant|SystemTime)::now\s*\(",

		Why: "use Hosted::Time::{Now_Millis,Now_Seconds,Now_Micros,Now_Nanos,Unix_Millis,Unix_Nanos,Clock}; only Hosted::Time reads ambient clocks",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Hosted_Time_And_Process_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "epoch_conversion",

		Pattern: r"duration_since\s*\(\s*(?:std::time::)?(?:SystemTime::)?UNIX_EPOCH",

		Why: "use Hosted::Time::{Unix_Millis::Fn,Unix_Nanos::Fn}; only Hosted::Time converts epoch timestamps",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Hosted_Time_And_File_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "default_hasher",

		Pattern: r"\bDefaultHasher::(?:new|default)\s*\(",

		Why: "use Hosted::Digest::{Fnv64,Stream,Bytes}; persisted/external ID sites are allowlisted",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Default_Hasher_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "local_atomic_write",

		Pattern: r"\bfn\s+Write_Atomic(?:_Bytes)?\b",

		Why: "use Hosted::File::{WriteAtomic,WriteAtomicBytes,WriteChanged,WriteChangedBytes}; only Hosted::File owns temporary files and rename",

		Language: Ratchet_Language::Rust,

		Allowed_Paths: Hosted_File_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "raw_ts_clock",

		Pattern: r"\b(?:Date\.now|performance\.now)\s*\(|\bnew\s+Date\s*\(\s*\)",

		Why: "use Common Clock SystemClock.WallMillis/Uptime; only Common Clock reads ambient TypeScript clocks",

		Language: Ratchet_Language::TypeScript,

		Allowed_Paths: Common_Clock_Allowed_Paths,
	},
	Ratchet_Rule {
		ID: "raw_ts_timer",

		Pattern: r"\b(?:window\.)?(?:setTimeout|setInterval)\s*\(",

		Why: "use Common Clock ScheduleTimeout/ScheduleInterval/Sleep; only Common Clock and the Wind timer proxy own host timers",

		Language: Ratchet_Language::TypeScript,

		Allowed_Paths: TypeScript_Timer_Allowed_Paths,
	},
];

/// Production Rust roots scanned by the ratchets.
const Rust_Roots: &[&str] = &["Element", "Substrate", "TelemetryStack"];

/// Directories never scanned as production Rust.
const Rust_Ignore_Directories: &[&str] = &[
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

fn Is_Test_File(Name: &str) -> bool {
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

/// Production TypeScript/JavaScript roots scanned by the TypeScript ratchets.
const TypeScript_Roots: &[&str] = &[
	"Element/Sky/Source",
	"Element/Cocoon/Source",
	"Element/Wind/Source",
	"Element/Common/TypeScript",
];

/// TypeScript/JavaScript source suffixes.
const TypeScript_Extensions: &[&str] =
	&[".ts", ".tsx", ".mts", ".cts", ".mjs", ".cjs", ".js", ".jsx"];

/// Directories never scanned as production TypeScript/JavaScript.
const TypeScript_Ignore_Directories: &[&str] = &[
	"Target",
	"target",
	"node_modules",
	".git",
	"Test",
	"Tests",
	"tests",
	"__tests__",
	"TestHarness",
	"vendor",
	"vendored",
	"third_party",
	"Generated",
	"generated",
	"dist",
	"Documentation",
	"fixtures",
	"fixture",
	"testdata",
	"coverage",
	".turbo",
	".astro",
	"Dependency",
	"doc",
];

fn Is_TypeScript_Test_File(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	if Lower.ends_with(".d.ts") {
		return true;
	}

	for Suffix in [
		".test.ts",
		".spec.ts",
		".test.tsx",
		".spec.tsx",
		".test.js",
		".spec.js",
		".test.mjs",
		".spec.mjs",
		".test.cjs",
		".spec.cjs",
	] {
		if Lower.ends_with(Suffix) {
			return true;
		}
	}

	if Lower.starts_with("test.")
		|| Lower.starts_with("test_")
		|| Lower.starts_with("test-")
	{
		return true;
	}

	matches!(Lower.as_str(), "test.ts" | "tests.ts" | "test.js" | "tests.js")
}

/// Whether one repository-relative path is allowed for a ratchet rule.
fn Ratchet_Path_Allowed(Rule: &Ratchet_Rule, Relative: &str) -> bool {
	Rule.Allowed_Paths.iter().any(|Allowed| {
		Relative == *Allowed
			|| (Allowed.ends_with('/') && Relative.starts_with(*Allowed))
	})
}

/// Parse one baseline count as a non-negative whole number.
fn Baseline_Count(Value: &serde_json::Value) -> Option<usize> {
	match Value {
		serde_json::Value::Number(Number) => {
			Number.as_u64().map(|Each| Each as usize)
		},

		serde_json::Value::String(Text) => Text.trim().parse::<usize>().ok(),

		_ => None,
	}
}

/// The validator's own source names every ratchet pattern in its docs and
/// regex table; it is not production debt and never counts.
const Ratchet_Allowed_Paths: &[&str] = &[
	"Element/Maintain/Configuration/Source/Validate/Check/Shared_Framework.rs",
];

/// Attributes of one syn item variant.
fn Item_Attrs(Item: &syn::Item) -> &[syn::Attribute] {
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
fn Is_Cfg_Test(Attr: &syn::Attribute) -> bool {
	let Tokens = Attr.meta.to_token_stream().to_string().replace(' ', "");

	Tokens == "cfg(test)"
		|| (Tokens.starts_with("cfg(all(") && Tokens.contains("test"))
}

/// 1-based inclusive line ranges of items carrying `#[cfg(test)]` in `Text`.
///
/// Shared with `Port_Channel_Literals` so every production ratchet excludes
/// inline test items the same way.
pub(crate) fn Test_Item_Ranges(Text: &str) -> Vec<(usize, usize)> {
	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	struct Collect<'a> {
		Ranges: &'a mut Vec<(usize, usize)>,
	}

	impl<'ast> syn::visit::Visit<'ast> for Collect<'_> {
		fn visit_item(&mut self, Item: &'ast syn::Item) {
			let Attrs = Item_Attrs(Item);

			if Attrs.iter().any(Is_Cfg_Test) {
				let Start = Attrs
					.iter()
					.map(|Attr| Attr.span().start().line)
					.min()
					.unwrap_or_else(|| Item.span().start().line);

				self.Ranges.push((Start, Item.span().end().line));

				return;
			}

			syn::visit::visit_item(self, Item);
		}
	}

	let mut Ranges: Vec<(usize, usize)> = Vec::new();

	{
		let mut Visitor = Collect { Ranges: &mut Ranges };

		syn::visit::Visit::visit_file(&mut Visitor, &File);
	}

	Ranges
}

fn Find_Fcd(Text: &str) -> Option<usize> {
	for (Index, _) in Text.match_indices(".fcd") {
		let Boundary = match Text.as_bytes().get(Index + 4).copied() {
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
const Fcd_Roots: &[&str] = &[
	"Element",
	"Substrate",
	"TelemetryStack",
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
const Fcd_Ignore_Directories: &[&str] = &[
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
const Fcd_Allowed_Prefixes: &[&str] = &[
	"Element/Maintain/Configuration/Source/Validate/",
	"Element/Maintain/Test/Validate",
	"Element/Maintain/Documentation/Rust/Validate.md",
];

fn Scan_Fcd_File(
	Root: &std::path::Path,

	File: &std::path::Path,

	Hits: &mut Vec<String>,
) {
	let Relative = Relative_To(Root, File);

	if Fcd_Allowed_Prefixes.iter().any(|Prefix| Relative.starts_with(*Prefix)) {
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
			::ValidateModel::Repository::Line_At(&Text, Index)
		));
	}
}

/// Collect every authored `.fcd` reference under `Root`, as `path:line`.
///
/// Scans the authored trees in `Fcd_Roots` plus the top-level files
/// (manifests, env files, README, ...) while skipping build output, vendored
/// dependencies and generated rustdoc. The validator's own sources/tests and
/// its reference doc are the only allowed mentions.
pub fn Fcd_Hits(Root: &std::path::Path) -> Vec<String> {
	let mut Hits: Vec<String> = Vec::new();

	let Walk_Options = Walk_Options {
		Extensions: None,

		Ignore_Directories: Fcd_Ignore_Directories,

		Ignore_File: None,

		Max_Bytes: Some(2 * 1024 * 1024),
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

	for (Name, Is_Directory, Is_File) in List_Directory(Root) {
		if Is_Directory || !Is_File {
			continue;
		}

		let File = Root.join(&Name);

		if std::fs::metadata(&File)
			.map(|Metadata| Metadata.len() <= 2 * 1024 * 1024)
			.unwrap_or(false)
		{
			Scan_Fcd_File(Root, &File, &mut Hits);
		}
	}

	Hits.sort();

	Hits
}

/// Collect the authored JSON manifests that must parse as strict JSON.
fn Collect_JSON_Manifests(Root: &std::path::Path) -> Vec<std::path::PathBuf> {
	let mut Paths: BBTreeSet<std::path::PathBuf> = BBTreeSet::new();

	let mut Add = |Path: std::path::PathBuf| {
		if Is_File(&Path) {
			Paths.insert(Path);
		}
	};

	for Name in ["package.json", "tsconfig.json", "jsconfig.json", "turbo.json"]
	{
		Add(Root.join(Name));
	}

	for Element in Hosted::Workspace::Element_Directories(Root) {
		for File in [
			"package.json",
			"tsconfig.json",
			"tsconfig.check.json",
			"jsconfig.json",
		] {
			Add(Element.join(File));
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

	Paths.into_iter().collect()
}

fn Show_Count(Value: &serde_json::Value) -> String {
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

/// One file's ratchet rule counts and bounded samples.
type Ratchet_Local =
	(BBTreeMap<&'static str, usize>, BBTreeMap<&'static str, Vec<String>>);

/// Scan one Rust source against the ratchet rules into local counts/samples.
fn Scan_Rust_Ratchet(
	Relative: &str,

	File: &std::path::Path,

	Rules: &[(&Ratchet_Rule, regex::Regex)],
) -> Option<Ratchet_Local> {
	let Ok(Text) = Read_Text(File) else {
		return None;
	};

	let mut Counts: BBTreeMap<&'static str, usize> = BBTreeMap::new();

	let mut Samples: BBTreeMap<&'static str, Vec<String>> = BBTreeMap::new();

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

		for Each in Rules {
			let Rule = Each.0;

			if Ratchet_Path_Allowed(Rule, Relative) {
				continue;
			}

			let Matches = Each.1.find_iter(Line).count();

			if Matches == 0 {
				continue;
			}

			*Counts.entry(Rule.ID).or_insert(0) += Matches;

			let Local_Samples = Samples.entry(Rule.ID).or_default();

			if Local_Samples.len() < 5 {
				Local_Samples.push(format!("{Relative}:{Number}"));
			}
		}
	}

	Some((Counts, Samples))
}

/// Scan one TypeScript source against the ratchet rules into local
/// counts/samples.
fn Scan_TypeScript_Ratchet(
	Relative: &str,

	File: &std::path::Path,

	Rules: &[(&Ratchet_Rule, regex::Regex)],
) -> Option<Ratchet_Local> {
	let Ok(Text) = Read_Text(File) else {
		return None;
	};

	let mut Counts: BBTreeMap<&'static str, usize> = BBTreeMap::new();

	let mut Samples: BBTreeMap<&'static str, Vec<String>> = BBTreeMap::new();

	let mut In_Block_Comment = false;

	for (Index, Line) in Text.lines().enumerate() {
		let Number = Index + 1;

		let Trimmed = Line.trim_start();

		if In_Block_Comment {
			if Line.contains("*/") {
				In_Block_Comment = false;
			}

			continue;
		}

		if Trimmed.starts_with("/*") {
			if !Line.contains("*/") {
				In_Block_Comment = true;
			}

			continue;
		}

		if Trimmed.starts_with("//") || Trimmed.starts_with('*') {
			continue;
		}

		for Each in Rules {
			let Rule = Each.0;

			if Ratchet_Path_Allowed(Rule, Relative) {
				continue;
			}

			let Matches = Each.1.find_iter(Line).count();

			if Matches == 0 {
				continue;
			}

			*Counts.entry(Rule.ID).or_insert(0) += Matches;

			let Local_Samples = Samples.entry(Rule.ID).or_default();

			if Local_Samples.len() < 5 {
				Local_Samples.push(format!("{Relative}:{Number}"));
			}
		}
	}

	Some((Counts, Samples))
}

/// Merge one file's ratchet counts and bounded samples in walk order.
fn Merge_Ratchet_Local(
	Counts: &mut BBTreeMap<&str, usize>,

	Samples: &mut BBTreeMap<&str, Vec<String>>,

	Local: Ratchet_Local,
) {
	let (Local_Counts, Local_Samples) = Local;

	for (ID, Count) in Local_Counts {
		if let Some(Total) = Counts.get_mut(ID) {
			*Total += Count;
		}
	}

	for (ID, Rows) in Local_Samples {
		if let Some(Target) = Samples.get_mut(ID) {
			for Row in Rows {
				if Target.len() < 5 {
					Target.push(Row);
				}
			}
		}
	}
}

/// Run the shared-framework checks; returns a report.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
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

	let mut Built_Scanned: usize = 0;

	let mut Built_Hits: Vec<String> = Vec::new();

	for Directory in &Built_Roots {
		if !Is_Directory(Directory) {
			continue;
		}

		let Walk_Options = Walk_Options {
			Extensions: Some(&[".js", ".mjs", ".html", ".css"]),

			Ignore_Directories: &["node_modules", "Target"],

			Ignore_File: None,

			Max_Bytes: Some(30 * 1024 * 1024),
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

	let mut Placeholder_Hits: Vec<String> = Vec::new();

	let Generated_Directory =
		Root.join(Common::Profile::Layout::Build::GeneratedDirectory::Const);

	let Generated_Walk_Options = Walk_Options {
		Extensions: None,

		Ignore_Directories: &[],

		Ignore_File: None,

		Max_Bytes: None,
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

	let mut Manifest_Errors: Vec<String> = Vec::new();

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

	let mut Element_Names: BBTreeSet<String> = BBTreeSet::new();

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

	let mut Layering_Violations: Vec<String> = Vec::new();

	for Crate in ["Substrate"] {
		let Directory = Root.join(Crate);

		if !Is_Directory(&Directory) {
			continue;
		}

		let Ignore_Cargo = |Name: &str| Name != "Cargo.toml";

		let Walk_Options = Walk_Options {
			Extensions: Some(&["Cargo.toml"]),

			Ignore_Directories: &[
				"Target",
				"node_modules",
				"Test",
				"Tests",
				"Generated",
			],

			Ignore_File: Some(&Ignore_Cargo),

			Max_Bytes: None,
		};

		let Manifests: BBTreeSet<std::path::PathBuf> =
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

			let mut Tables: Vec<&toml::Value> = Vec::new();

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

					if Path_Spec
						.map(|Path| {
							Path.starts_with("Element/")
								|| Path.contains("/Element/")
						})
						.unwrap_or(false)
						|| Element_Names.contains(Key)
					{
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

	let mut Counts: BBTreeMap<&str, usize> =
		Ratchet_Rules.iter().map(|Rule| (Rule.ID, 0usize)).collect();

	let mut Samples: BBTreeMap<&str, Vec<String>> =
		Ratchet_Rules.iter().map(|Rule| (Rule.ID, Vec::new())).collect();

	let Rules: Vec<(&Ratchet_Rule, regex::Regex)> = Ratchet_Rules
		.iter()
		.filter_map(|Rule| {
			Hosted::Regex::Compile::Fn(Rule.Pattern)
				.ok()
				.map(|Regex| (Rule, Regex))
		})
		.collect();

	let mut Rust_Rules: Vec<(&Ratchet_Rule, regex::Regex)> = Vec::new();

	let mut TypeScript_Rules: Vec<(&Ratchet_Rule, regex::Regex)> = Vec::new();

	for (Rule, Regex) in Rules {
		match Rule.Language {
			Ratchet_Language::Rust => Rust_Rules.push((Rule, Regex)),

			Ratchet_Language::TypeScript => {
				TypeScript_Rules.push((Rule, Regex))
			},
		}
	}

	let mut Rust_Files_Scanned: usize = 0;

	let Ignore_Rust = |Name: &str| Is_Test_File(Name);

	let mut Rust_Candidates: Vec<(String, std::path::PathBuf)> = Vec::new();

	for Directory in Rust_Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		let Walk_Options = Walk_Options {
			Extensions: Some(&[".rs"]),

			Ignore_Directories: Rust_Ignore_Directories,

			Ignore_File: Some(&Ignore_Rust),

			Max_Bytes: None,
		};

		for File in Walk(&Start, &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Ratchet_Allowed_Paths.contains(&Relative.as_str())
				|| Test_Harness_Allowed_Paths
					.iter()
					.any(|Prefix| Relative.starts_with(*Prefix))
			{
				continue;
			}

			Rust_Candidates.push((Relative, File));
		}
	}

	// Each Rust source is scanned against the ratchet rules independently; scan
	// concurrently on the shared Maintain pool and merge counts/samples in walk
	// order below so five-sample caps and rule totals match a sequential pass.
	let Rust_Scans: Vec<Option<Ratchet_Local>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&Rust_Candidates,
			|(Relative, File)| {
				Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					Scan_Rust_Ratchet(Relative, File, &Rust_Rules),
				)
			},
		)
		.unwrap_or_else(|_| {
			Rust_Candidates
				.iter()
				.map(|(Relative, File)| {
					Scan_Rust_Ratchet(Relative, File, &Rust_Rules)
				})
				.collect()
		});

	for Scan in Rust_Scans {
		let Some(Local) = Scan else {
			continue;
		};

		Rust_Files_Scanned += 1;

		Merge_Ratchet_Local(&mut Counts, &mut Samples, Local);
	}

	Report.Info(
		"rust scan",
		&format!("{Rust_Files_Scanned} production Rust file(s) scanned"),
	);

	let mut TypeScript_Files_Scanned: usize = 0;

	let Ignore_TypeScript = |Name: &str| Is_TypeScript_Test_File(Name);

	let mut TypeScript_Candidates: Vec<(String, std::path::PathBuf)> =
		Vec::new();

	for Directory in TypeScript_Roots {
		let Start = Root.join(Directory);

		if !Is_Directory(&Start) {
			continue;
		}

		let Walk_Options = Walk_Options {
			Extensions: Some(TypeScript_Extensions),

			Ignore_Directories: TypeScript_Ignore_Directories,

			Ignore_File: Some(&Ignore_TypeScript),

			Max_Bytes: None,
		};

		for File in Walk(&Start, &Walk_Options) {
			let Relative = Relative_To(&Root, &File);

			if Ratchet_Allowed_Paths.contains(&Relative.as_str())
				|| Test_Harness_Allowed_Paths
					.iter()
					.any(|Prefix| Relative.starts_with(*Prefix))
			{
				continue;
			}

			TypeScript_Candidates.push((Relative, File));
		}
	}

	// Each TypeScript source is scanned against the ratchet rules
	// independently; scan concurrently on the shared Maintain pool and merge
	// counts/samples in walk order below so five-sample caps and rule totals
	// match a sequential pass.
	let TypeScript_Scans: Vec<Option<Ratchet_Local>> =
		::Runtime::Pool::Ordered::Fn::Fn(
			&TypeScript_Candidates,
			|(Relative, File)| {
				Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
					Scan_TypeScript_Ratchet(Relative, File, &TypeScript_Rules),
				)
			},
		)
		.unwrap_or_else(|_| {
			TypeScript_Candidates
				.iter()
				.map(|(Relative, File)| {
					Scan_TypeScript_Ratchet(Relative, File, &TypeScript_Rules)
				})
				.collect()
		});

	for Scan in TypeScript_Scans {
		let Some(Local) = Scan else {
			continue;
		};

		TypeScript_Files_Scanned += 1;

		Merge_Ratchet_Local(&mut Counts, &mut Samples, Local);
	}

	Report.Info(
		"typescript scan",
		&format!(
			"{TypeScript_Files_Scanned} production TypeScript file(s) scanned"
		),
	);

	if Options.Update_Baseline {
		let mut Existing_Rules: BBTreeMap<String, usize> = BBTreeMap::new();

		let mut Baseline_Present = false;

		if Is_File(&Baseline_Path) {
			Baseline_Present = true;

			match Read_JSON(&Baseline_Path) {
				Ok(Value) => {
					if let Some(Rules) = Value
						.get("Rules")
						.and_then(serde_json::Value::as_object)
					{
						for (Key, Each) in Rules {
							if let Some(Count) = Baseline_Count(Each) {
								Existing_Rules.insert(Key.clone(), Count);
							}
						}
					}
				},

				Err(Error) => {
					Report.Error(
						"update ratchet baseline",
						&format!(
							"the existing baseline is invalid; fix it before updating: {Error}"
						),
					);

					return Report;
				},
			}
		}

		let mut Refused = false;

		if Baseline_Present {
			for Rule in Ratchet_Rules {
				let Count = Counts.get(Rule.ID).copied().unwrap_or(0);

				match Existing_Rules.get(Rule.ID) {
					Some(Allowed) if Count > *Allowed => {
						let Rule_Samples =
							Samples.get(Rule.ID).cloned().unwrap_or_default();

						Report.Error(
							&format!("ratchet {} grew", Rule.ID),

							&format!(
								"{Count} occurrence(s) > baseline {Allowed} (+{}); removal-only baseline refuses to raise an allowance; {}; samples: {}",

								Count - *Allowed,

								Rule.Why,

								Sample(&Rule_Samples, 8)
							),
						);

						Refused = true;
					},

					None if Count > 0 => {
						let Rule_Samples =
							Samples.get(Rule.ID).cloned().unwrap_or_default();

						Report.Error(
							&format!(
								"ratchet {} is not in the baseline",

								Rule.ID
							),

							&format!(
								"{Count} occurrence(s) with no measured allowance; add the measured baseline entry before updating; {}; samples: {}",

								Rule.Why,

								Sample(&Rule_Samples, 8)
							),
						);

						Refused = true;
					},

					_ => {},
				}
			}
		}

		if Refused {
			Report.Error(
				"baseline not updated",

				"removal-only ratchet: --UpdateBaseline only lowers or preserves existing counts and never adds unmeasured allowances",
			);

			return Report;
		}

		let mut Rule_Counts = serde_json::Map::new();

		for Rule in Ratchet_Rules {
			Rule_Counts.insert(
				Rule.ID.to_string(),
				serde_json::json!(Counts.get(Rule.ID).copied().unwrap_or(0)),
			);
		}

		let Value = serde_json::json!({
			"GeneratedBy": "Maintain Validate --Only shared-framework --UpdateBaseline",
			"Note": "Per-rule occurrence counts for production Rust and TypeScript/JavaScript outside tests. Removal-only: --UpdateBaseline only lowers or preserves existing counts and never adds unmeasured allowances; re-run it to lock in a reduction.",
			"Policy": "removal-only",
			"Rules": Rule_Counts,
			"Schema": 1,
		});

		match Write_JSON(&Baseline_Path, &Value) {
			Ok(()) => Report.Info("baseline updated", Baseline_Relative),

			Err(Error) => Report.Error("write ratchet baseline", &Error),
		}

		return Report;
	}

	let mut Baseline: Option<serde_json::Map<String, serde_json::Value>> = None;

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

	for Rule in Ratchet_Rules {
		let ID = Rule.ID;

		let Count = Counts.get(ID).copied().unwrap_or(0);

		let Some(Rules) = &Baseline else {
			Report.Warn(
				&format!("ratchet {ID}"),
				&format!("{Count} occurrence(s); no baseline ({})", Rule.Why),
			);

			continue;
		};

		let Some(Value) = Rules.get(ID) else {
			Report.Error(
				&format!("ratchet {ID} baseline"),

				&format!(
					"rule {ID} is missing from {Baseline_Relative}; record its measured count (0 when clean)"
				),
			);

			continue;
		};

		let Allowed = Baseline_Count(Value).unwrap_or(0);

		if Count > Allowed {
			let Rule_Samples = Samples.get(ID).cloned().unwrap_or_default();

			Report.Error(
				&format!("ratchet {ID} regressed"),
				&format!(
					"{Count} occurrence(s) > baseline {Allowed} (+{}); {}; samples: {}",
					Count - Allowed,
					Rule.Why,
					Sample(&Rule_Samples, 8)
				),
			);
		} else if Count < Allowed {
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
