//! # Format::Exclusion::Model: the typed exclusion rule and category rows
//!
//! ## Contract
//!
//! - `Group`: the closed exclusion category of a `Rule`; `All` is the canonical
//!   projection order, `Title()` names the category in `rustfmt.toml` comments
//!   and `Comment()` is the `.prettierignore` section prose.
//! - `Rule`: one exclusion concept with its exact projection into
//!   `.prettierignore` (`Prettier`), `rustfmt.toml` (`Rustfmt`),
//!   `.vscode/settings.json` (`Files_Exclude`, `Watcher_Exclude`,
//!   `Search_Exclude`, `Format_Files`, `Excluded_Folder`) and the Format walk
//!   (`Prune`, `Suffix`, `Vendored`).
//!
//! ## Limits
//!
//! - Rows only; rendering, validation, projection and the walk predicates stay
//!   in the sibling modules.

/// The closed exclusion category of a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
	Vendored,

	CargoOutput,

	Rustdoc,

	JavaScriptCache,

	Generated,

	RestCompile,

	Shell,

	Frozen,

	Environment,

	GitHub,

	Graphviz,

	Editor,

	WalkOnly,
}

impl Group {
	/// Every group in canonical projection order.
	pub const All: &'static [Group] = &[
		Group::Vendored,
		Group::CargoOutput,
		Group::Rustdoc,
		Group::JavaScriptCache,
		Group::Generated,
		Group::RestCompile,
		Group::Shell,
		Group::Frozen,
		Group::Environment,
		Group::GitHub,
		Group::Graphviz,
		Group::Editor,
		Group::WalkOnly,
	];

	/// The category title used in generated comments.
	pub fn Title(&self) -> &'static str {
		match self {
			Group::Vendored => "Vendored upstream code",

			Group::CargoOutput => "Cargo build output",

			Group::Rustdoc => "Rustdoc + cargo-doc output",

			Group::JavaScriptCache => "JS/TS build + cache trees",

			Group::Generated => "Project-internal codegen output",

			Group::RestCompile => "Rest Compile output",

			Group::Shell => "Shell scripts",

			Group::Frozen => "Frozen and vendored trees",

			Group::Environment => {
				"Environment, lockfiles, logs and editor noise"
			},

			Group::GitHub => "GitHub CI/CD config and meta files (all levels).",

			Group::Graphviz => "Graphviz diagram sources.",

			Group::Editor => "Editor / settings mirrors",

			Group::WalkOnly => "Format walk fences",
		}
	}

	/// The `.prettierignore` section prose, lines without the leading `# `.
	pub fn Comment(&self) -> &'static str {
		match self {
			Group::Vendored => {
				"Vendored upstream code\nOnly the real forks are excluded. The trailing slash makes this a\ndirectory-only pattern: it matches each child of Dependency/*/Dependency/\n(Editor, Gnls, MonacoEditor, ...) and skips their contents, while the files\nthat sit directly at that level - README.md, CHANGELOG.md, LICENSE,\nCODE_OF_CONDUCT.md, .gitmodules - are still formatted."
			},

			Group::CargoOutput => {
				"Cargo build output\nBuild-script artefacts. Tauri's codegen stages binary asset payloads under\n`.sh` / arbitrary filenames here; many are not valid UTF-8 and Prettier\ncrashes on them."
			},

			Group::Rustdoc => {
				"Rustdoc + cargo-doc output\nRustdoc output only. Documentation/Rust/README.md and the sibling prose are\nhand-written and must be formatted; only the generated trees are skipped."
			},

			Group::JavaScriptCache => "JS/TS build + cache trees",

			Group::Generated => {
				"Project-internal codegen output\nVine.proto -> tonic, Sky channel codegen, Maintain protocol projections, etc."
			},

			Group::RestCompile => {
				"Rest Compile output\nEach Element package writes compiled .js under Element/<Name>/Configuration/\n(Route.js, ...) with source maps beside them. Rest Compile formats and\nprovenance-stamps its generated output, so the generated-file fence skips it;\nthe maps stay excluded here. The authored Source/Configuration/ tree is real\nsource and stays formatted."
			},

			Group::Shell => {
				"Shell scripts\nshfmt owns these (`Maintain Format --Only shell`, and the editor's\n[shellscript] formatter). Prettier's shell plugin puts a space after\nredirection operators where shfmt does not, so two formatters on one file\nflip it back and forth."
			},

			Group::Frozen => "Frozen and vendored trees",

			Group::Environment => {
				"Environment, lockfiles, logs and editor noise"
			},

			Group::GitHub => "GitHub CI/CD config and meta files (all levels).",

			Group::Graphviz => "Graphviz diagram sources.",

			Group::Editor => "Editor / settings mirrors",

			Group::WalkOnly => "Format walk fences",
		}
	}
}

/// One exclusion concept with every consumer projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
	/// Stable concept name used in validation diagnostics.
	pub Name: &'static str,

	/// The closed exclusion category.
	pub Group: Group,

	/// Exact `.prettierignore` pattern lines.
	pub Prettier: &'static [&'static str],

	/// Exact `rustfmt.toml` `ignore` array entries.
	pub Rustfmt: &'static [&'static str],

	/// `.vscode/settings.json` `files.exclude` entries with their boolean
	/// value.
	pub Files_Exclude: &'static [(&'static str, bool)],

	/// `.vscode/settings.json` `files.watcherExclude` keys.
	pub Watcher_Exclude: &'static [&'static str],

	/// `.vscode/settings.json` `search.exclude` entries with their boolean
	/// value.
	pub Search_Exclude: &'static [(&'static str, bool)],

	/// `.vscode/settings.json` `formatFiles.excludePattern` comma-separated
	/// fragments.
	pub Format_Files: &'static [&'static str],

	/// `.vscode/settings.json` `formatFiles.excludedFolders` entries.
	pub Excluded_Folder: &'static [&'static str],

	/// Format walk directory names pruned at any depth.
	pub Prune: &'static [&'static str],

	/// Format walk directory suffix segment lists.
	pub Suffix: &'static [&'static [&'static str]],

	/// Whether the rule is the positional
	/// `Dependency/<Vendor>/Dependency/<Fork>` fence.
	pub Vendored: bool,
}

/// Validates one Rule row: Name is required.
pub fn Validate_Rule(Body: &Rule) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("FormatRule: Name is required"));
	}

	Ok(())
}

// Canonical FormatRule Container kind (`Body = Rule`).
Carrier::Define_Container_Kind!(
	RuleKind,
	"FormatRule",
	Rule,
	Columns = [
		"Name",
		"Group",
		"Prettier",
		"Rustfmt",
		"Files_Exclude",
		"Watcher_Exclude",
		"Search_Exclude",
		"Format_Files",
		"Excluded_Folder",
		"Prune",
		"Suffix",
		"Vendored"
	],
	Validate = Validate_Rule
);

/// Canonical Container row for one Rule.
pub type RuleContainer = Carrier::Row<RuleKind>;

impl Rule {
	/// Wraps this Rule row as one canonical Container row.
	pub fn As_Container(&self) -> RuleContainer {
		RuleContainer::From_Body(
			format!("FormatRule:{}", self.Name),
			self.clone(),
		)
	}
}
