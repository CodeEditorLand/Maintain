//! # Format::Exclusion::Model: the typed exclusion rule and category rows
//!
//! ## Contract
//!
//! - `Group`: the closed exclusion category of a `Rule`, declared once by
//!   `Define_Exclusion_Group!` from one row per category: the enum, `All` (the
//!   canonical projection order), `Title()` (the `rustfmt.toml` comment name)
//!   and `Comment()` (the `.prettierignore` section prose) all come from that
//!   one declaration.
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

/// Declares the closed exclusion group with its title and comment prose from one
/// authored row per group.
macro_rules! Define_Exclusion_Group {
	($(
		$Variant:ident => {
			Title: $Title:literal,
			Comment: $Comment:literal $(,)?
		}
	),+ $(,)?
	) => {
		/// The closed exclusion category of a rule.
		#[derive(Debug, Clone, Copy, PartialEq, Eq)]
		pub enum Group {
			$($Variant,)+
		}

		impl Group {
			/// Every group in canonical projection order.
			pub const All: &'static [Group] = &[$(Group::$Variant),+];

			/// The category title used in generated comments.
			pub fn Title(&self) -> &'static str {
				match self {
					$(Group::$Variant => $Title,)+
				}
			}

			/// The `.prettierignore` section prose, lines without the leading `# `.
			pub fn Comment(&self) -> &'static str {
				match self {
					$(Group::$Variant => $Comment,)+
				}
			}
		}
	};
}

Define_Exclusion_Group! {
	Vendored => {
		Title: "Vendored upstream code",
		Comment: "Vendored upstream code\nOnly the real forks are excluded. The trailing slash makes this a\ndirectory-only pattern: it matches each child of Dependency/*/Dependency/\n(Editor, Gnls, MonacoEditor, ...) and skips their contents, while the files\nthat sit directly at that level - README.md, CHANGELOG.md, LICENSE,\nCODE_OF_CONDUCT.md, .gitmodules - are still formatted.",
	},

	CargoOutput => {
		Title: "Cargo build output",
		Comment: "Cargo build output\nBuild-script artefacts. Tauri's codegen stages binary asset payloads under\n`.sh` / arbitrary filenames here; many are not valid UTF-8 and Prettier\ncrashes on them.",
	},

	Rustdoc => {
		Title: "Rustdoc + cargo-doc output",
		Comment: "Rustdoc + cargo-doc output\nRustdoc output only. Documentation/Rust/README.md and the sibling prose are\nhand-written and must be formatted; only the generated trees are skipped.",
	},

	JavaScriptCache => {
		Title: "JS/TS build + cache trees",
		Comment: "JS/TS build + cache trees",
	},

	Generated => {
		Title: "Project-internal codegen output",
		Comment: "Project-internal codegen output\nVine.proto -> tonic, Sky channel codegen, Maintain protocol projections, etc.",
	},

	RestCompile => {
		Title: "Rest Compile output",
		Comment: "Rest Compile output\nEach Element package writes compiled .js under Element/<Name>/Configuration/\n(Route.js, ...) with source maps beside them. Rest Compile formats and\nprovenance-stamps its generated output, so the generated-file fence skips it;\nthe maps stay excluded here. The authored Source/Configuration/ tree is real\nsource and stays formatted.",
	},

	Shell => {
		Title: "Shell scripts",
		Comment: "Shell scripts\nshfmt owns these (`Maintain Format --Only shell`, and the editor's\n[shellscript] formatter). Prettier's shell plugin puts a space after\nredirection operators where shfmt does not, so two formatters on one file\nflip it back and forth.",
	},

	Frozen => {
		Title: "Frozen and vendored trees",
		Comment: "Frozen and vendored trees",
	},

	Environment => {
		Title: "Environment, lockfiles, logs and editor noise",
		Comment: "Environment, lockfiles, logs and editor noise",
	},

	GitHub => {
		Title: "GitHub CI/CD config and meta files (all levels).",
		Comment: "GitHub CI/CD config and meta files (all levels).",
	},

	Graphviz => {
		Title: "Graphviz diagram sources.",
		Comment: "Graphviz diagram sources.",
	},

	Editor => {
		Title: "Editor / settings mirrors",
		Comment: "Editor / settings mirrors",
	},

	WalkOnly => {
		Title: "Format walk fences",
		Comment: "Format walk fences",
	},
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