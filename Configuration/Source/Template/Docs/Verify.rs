//! # Template::Docs::Verify: authored docs link/count and docs-cache verification
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<(), String>`: runs `Verify` under
//!   `Hosted::Stage::Measure`, emits one `Maintain.Documentation.Publish.Docs`
//!   Stage record (`Cache=Uncached`, `Why=Always_Run`, `Changed=false`,
//!   `Success=Passed`) through `Generator::Stage::Record`, and returns the
//!   joined failure causes on failure.
//! - `Verify(LandRoot) -> Result<Outcome, String>`: read-only checks: canonical
//!   Element link map from `Element/*` directories plus Land/Editor;
//!   `Element/README.md` card count/links against `Template::Registry`;
//!   authored Element README self/Land links; authored GitHub docs (including
//!   nested subdirectories under `Documentation/GitHub` and
//!   `Element/*/Documentation/GitHub`) known reference links and Element count
//!   mentions; removed projection/metadata claims (`Catalog::JSON`,
//!   `Catalog::Ledger_JSON`, `Catalog::Schema`, `Land.DerivationCatalog/1`,
//!   `Registry::JSON`, `Generator_Value`, `Ledger_Value`,
//!   `WorkspaceTopology::Render`/`Emit`, `Projection_Texts`,
//!   `Owner::Ownership_Inputs`, deleted
//!   `Element/Maintain/Generator/Source/Registry` and old Maintain leaf-crate
//!   paths such as `Codegen/Source`, `CodegenGenerator`, `Derive/Source/DTO`,
//!   `Configuration/Source/Build/Transaction/Mountain` and the moved
//!   `Configuration/Source/<Context>` paths, old ValidateModel,
//!   Dependency/ServiceGraph, KnowledgeCore, TemplateCore, PerformanceCore,
//!   PerformanceDocumentation, Manual, Facts, ToolsCore, ConfigurationCore,
//!   Census, CLIEliminate, MaintainDeclaration and DocumentationCore,
//!   RunFallback, RunVariable, RunArgument, RunSwitch, BuildVariable,
//!   BuildFallback, BuildTarget, BuildEnvironment, BuildManifest, BuildError,
//!   BuildArgument, RunError, RunRender, RunWorkbench, RunMerge,
//!   RunProfileModel, RunResolve, RunLog, RunWatcher, RunConfig, RunProfile,
//!   LanguageAssociations, AssetTables, ContributionGraph, VerificationMatrix,
//!   FeatureMatrix and WorkspaceTopology moved source paths and
//!   `Validate::{Report,Options,Repository,Parse}` symbols, plus stale symbol
//!   claims such as `Derive::DTO`, `Derive::Transport`, `Derive::*::Registry`,
//!   `Codegen::Product::Environment`, `Codegen::Output::Tier`,
//!   `Codegen::Contract` and `Codegen::Sync`; Generator-crate symbols
//!   `Codegen::Engine::{Emit,Show,Table}`, `Codegen::Engine::{` and
//!   `Codegen::Output::Eliminated` must be qualified as
//!   `Generator::Codegen::...`); every `Element/Maintain/` source path
//!   mentioned in authored docs must exist in the tree (globs and build outputs
//!   under `Element/Maintain/Target/` excluded), and relative
//!   `Configuration/Source/...` paths in active Element docs must resolve under
//!   their owning Element (the workspace-excluded Water research archive is
//!   skipped), and in top-level `Documentation/GitHub/` docs must resolve under
//!   `Element/Maintain/`; relative Markdown links in authored docs must resolve
//!   relative to the doc directory or repo root (inline and reference-style
//!   definitions; external/anchor/root links excluded); GitHub coverage matrix
//!   derived counts and the fact/certificate-derived gap register through
//!   `ToolsCore::CoverageMatrix::Verify_At`; stale Template index, Manual tree
//!   and CoverageMatrix `--Fix` cache markers (input digest or recorded output
//!   mismatch) when the cache is enabled.
//! - `MUST` never write files or cache entries and never share or merge
//!   per-Element rustdoc target directories.

/// Semantic stage id of the docs verification record.
pub const Stage: &str = "Maintain.Documentation.Publish.Docs";

/// Source owner path recorded on the docs verification stage record.
pub const Owner: &str =
	"Element/Maintain/Configuration/Source/Template/Docs/Verify.rs";

/// Removed projection/metadata claims that authored docs must no longer make.
const Stale_Claims: &[&str] = &[
	"Catalog::JSON",
	"Catalog::Ledger_JSON",
	"Catalog::Schema",
	"Land.DerivationCatalog/1",
	"Registry::JSON",
	"Generator_Value",
	"Ledger_Value",
	"WorkspaceTopology::Render",
	"WorkspaceTopology::Emit",
	"Projection_Texts",
	"Owner::Ownership_Inputs",
	"Element/Maintain/Generator/Source/Registry",
	"Codegen/Source",
	"CodegenGenerator",
	"Derive/Source/DTO",
	"Element/Maintain/Configuration/Source/Build/Transaction/Mountain",
	"Element/Maintain/Configuration/Source/Derive",
	"Element/Maintain/Configuration/Source/Format",
	"Element/Maintain/Configuration/Source/Query",
	"Element/Maintain/Configuration/Source/Release",
	"Element/Maintain/Configuration/Source/Repository",
	"Element/Maintain/Configuration/Source/Boundary",
	"Element/Maintain/Configuration/Source/Container",
	"Element/Maintain/Configuration/Source/DecisionPolicy",
	"Element/Maintain/Configuration/Source/Fixture",
	"Element/Maintain/Configuration/Source/Manifest",
	"Element/Maintain/Configuration/Source/Mine",
	"Element/Maintain/Configuration/Source/Plan",
	"Element/Maintain/Configuration/Source/Receipt",
	"Element/Maintain/Configuration/Source/Reconcile",
	"Element/Maintain/Configuration/Source/Resolve",
	"Element/Maintain/Configuration/Source/Serve",
	"Element/Maintain/Configuration/Source/StateAuthority",
	"Element/Maintain/Configuration/Source/Transfer",
	"Element/Maintain/Configuration/Source/Verify",
	"Element/Maintain/Configuration/Source/Viewer",
	"Element/Maintain/Configuration/Source/Watch",
	"Element/Maintain/Configuration/Source/Validate/Report",
	"Element/Maintain/Configuration/Source/Validate/Options",
	"Element/Maintain/Configuration/Source/Validate/Repository",
	"Element/Maintain/Configuration/Source/Validate/Parse",
	"Element/Maintain/Configuration/Source/Dependency",
	"Element/Maintain/Configuration/Source/ServiceGraph",
	"SpawnCocoonIOForwarders",
	"Configuration/Source/VSCode/Parse/Read_Fact.rs",
	"Configuration/Source/VSCode/Parse/Protocol_Table.rs",
	"Validate::Report",
	"Validate::Options",
	"Validate::Repository",
	"Validate::Parse",
	"Element/Maintain/CodegenOutput/Source/Output/Tier",
	"Element/Maintain/CodegenOutput/Source/Output/Transport",
	"Element/Maintain/CodegenContract/Source/Derivation/DTO",
	"Element/Maintain/CodegenContract/Source/Generator/DTO",
	"Element/Maintain/CodegenProduct/Source/ProductIdentity.ts",
	"Derive::DTO",
	"Derive::Transport",
	"Codegen::Product::Environment",
	"Codegen::Output::Tier",
	"Codegen::Output::Transport",
	"Codegen::Generator::DTO",
	"Codegen::Derivation::DTO",
	"Codegen::Contract",
	"Codegen::Sync",
	"Element/Maintain/Configuration/Source/Knowledge/Ask",
	"Element/Maintain/Configuration/Source/Knowledge/Claim",
	"Element/Maintain/Configuration/Source/Knowledge/Dispatch",
	"Element/Maintain/Configuration/Source/Knowledge/Duplicate",
	"Element/Maintain/Configuration/Source/Knowledge/Ingest",
	"Element/Maintain/Configuration/Source/Knowledge/Publish",
	"Element/Maintain/Configuration/Source/Knowledge/Reconcile",
	"Element/Maintain/Configuration/Source/Knowledge/Round",
	"Element/Maintain/Configuration/Source/Knowledge/Workaround",
	"Element/Maintain/Configuration/Source/Knowledge/Flow",
	"Element/Maintain/Configuration/Source/Knowledge/Cycle",
	"Element/Maintain/Configuration/Source/Knowledge/Store",
	"Element/Maintain/Configuration/Source/Performance/Metrics/Documentation",
	"Element/Maintain/Configuration/Source/Template/Stage",
	"Element/Maintain/Configuration/Source/Template/CargoConfig",
	"Element/Maintain/Configuration/Source/Template/TsconfigCheck",
	"Element/Maintain/Configuration/Source/Template/NPMrc",
	"Element/Maintain/Configuration/Source/Template/Index",
	"Element/Maintain/Configuration/Source/Template/Render",
	"Element/Maintain/Configuration/Source/Template/Model",
	"Performance::Metrics::Documentation",
	"Template::Stage",
	"Template::CargoConfig",
	"Template::TsconfigCheck",
	"Template::NPMrc",
	"Template::Index",
	"Template::Render",
	"Template::Model",
	"Derive::*::Registry",
	"Element/Maintain/Configuration/Source/Manual/JSON",
	"Element/Maintain/Configuration/Source/Manual/Lexeme",
	"Element/Maintain/Configuration/Source/Manual/Model",
	"Element/Maintain/Configuration/Source/Manual/Pages",
	"Element/Maintain/Configuration/Source/Manual/Paths",
	"Element/Maintain/Configuration/Source/Manual/Render",
	"Element/Maintain/Configuration/Source/Manual/Text",
	"Element/Maintain/Configuration/Source/Manual/Write",
	"Element/Maintain/Configuration/Source/Facts",
	"Element/Maintain/Configuration/Source/Tools/BuildConfig",
	"Element/Maintain/Configuration/Source/Tools/CoverageMatrix",
	"Element/Maintain/Configuration/Source/Tools/NLS",
	"Element/Maintain/Configuration/Source/Tools/PruneIncremental",
	"Element/Maintain/Configuration/Source/Tools/TauriConfig",
	"Element/Maintain/Configuration/Source/Tools/TauriGlobalAPI",
	"Element/Maintain/Configuration/Source/Tools/TauriScripts",
	"Element/Maintain/Configuration/Source/Configuration/Binary",
	"Element/Maintain/Configuration/Source/Configuration/CLI",
	"Element/Maintain/Configuration/Source/Configuration/Environment",
	"Element/Maintain/Configuration/Source/Configuration/Feature",
	"Element/Maintain/Configuration/Source/Configuration/Output",
	"Element/Maintain/Configuration/Source/Configuration/Parse",
	"Element/Maintain/Configuration/Source/Configuration/Template",
	"Element/Maintain/Configuration/Source/Performance/Catalog",
	"Element/Maintain/Configuration/Source/Performance/Contract",
	"Element/Maintain/Configuration/Source/Performance/Evaluate",
	"Element/Maintain/Configuration/Source/Performance/Model",
	"Element/Maintain/Configuration/Source/Performance/Store",
	"Element/Maintain/Configuration/Source/Census",
	"Element/Maintain/Configuration/Source/CLI/Eliminate",
	"Element/Maintain/Configuration/Source/Adapter",
	"Element/Maintain/Configuration/Source/Assembly",
	"Element/Maintain/Configuration/Source/Uses",
	"CLI::Eliminate",
	"Element/Maintain/Configuration/Source/Documentation/Active",
	"Element/Maintain/Configuration/Source/Documentation/Header",
	"Element/Maintain/Configuration/Source/Documentation/Policy",
	"Element/Maintain/Configuration/Source/Documentation/Scope",
	"Element/Maintain/Configuration/Source/Documentation/Tree",
	"Element/Maintain/Configuration/Source/Documentation/Verb",
	"Element/Maintain/Configuration/Source/Documentation/_headers",
	"Element/Maintain/Configuration/Source/Run/Setup/Argument",
	"Element/Maintain/Configuration/Source/Run/Entry/Error",
	"Element/Maintain/Configuration/Source/Run/Setup/Config",
	"Element/Maintain/Configuration/Source/Run/Setup/Profile",
	"Element/Maintain/Configuration/Source/Run/Values",
	"Element/Maintain/Configuration/Source/Run/Lifecycle/Log",
	"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher",
	"Element/Maintain/Configuration/Source/Build/Contract/Fallback",
	"Element/Maintain/Configuration/Source/Build/Contract/Target",
	"Element/Maintain/Configuration/Source/Build/Contract/Environment",
	"Element/Maintain/Configuration/Source/Build/Contract/Manifest",
	"Element/Maintain/Configuration/Source/Build/Contract/Error",
	"Element/Maintain/Configuration/Source/Build/Contract/Argument",
	"Element/Maintain/Configuration/Source/LanguageAssociations/Model",
	"Element/Maintain/Configuration/Source/LanguageAssociations/Compute",
	"Element/Maintain/Configuration/Source/LanguageAssociations/Facts",
	"Element/Maintain/Configuration/Source/AssetTables/Model",
	"Element/Maintain/Configuration/Source/AssetTables/Compute",
	"Element/Maintain/Configuration/Source/AssetTables/Facts",
	"Element/Maintain/Configuration/Source/ContributionGraph/Model",
	"Element/Maintain/Configuration/Source/ContributionGraph/Facts",
	"Element/Maintain/Configuration/Source/VerificationMatrix/Model",
	"Element/Maintain/Configuration/Source/VerificationMatrix/Render",
	"Element/Maintain/Configuration/Source/VerificationMatrix/Evaluate",
	"Element/Maintain/Configuration/Source/VerificationMatrix/Registry",
	"Element/Maintain/Configuration/Source/FeatureMatrix/Contract",
	"Element/Maintain/Configuration/Source/FeatureMatrix/Cargo",
	"Element/Maintain/Configuration/Source/FeatureMatrix/Facts",
	"Element/Maintain/Configuration/Source/Build/Resolution/WorkspaceTopology",
];

/// Generator-crate codegen symbols that authored docs must qualify with
/// `Generator::`.
const Qualified_Codegen_Symbols: &[&str] = &[
	"Codegen::Engine::Emit",
	"Codegen::Engine::Show",
	"Codegen::Engine::Table",
	"Codegen::Engine::{",
	"Codegen::Output::Eliminated",
];

/// Result of one authored-docs verification pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Authored Element README files checked.
	pub Element_Readmes: usize,

	/// Authored GitHub Markdown files checked.
	pub GitHub_Docs: usize,

	/// Reference links checked against canonical URLs.
	pub Links: usize,

	/// Derived count checks performed.
	pub Counts: usize,

	/// Docs cache markers checked for staleness.
	pub Caches: usize,

	/// Every failure cause, in deterministic order.
	pub Failures: Vec<String>,
}

impl Outcome {
	/// Whether every authored docs link/count and cache check passed.
	pub fn Passed(&self) -> bool { self.Failures.is_empty() }
}

/// Verify authored Element/GitHub docs links/counts and docs cache markers,
/// emitting one Stage record for Performance::Metrics and Publish/Cross.
///
/// # Errors
///
/// Returns the joined verification failure causes when any check fails.
pub fn Fn(LandRoot: &Path) -> Result<(), String> {
	let (Result, Measured) = Hosted::Stage::Measure(|| Verify(LandRoot));

	let Success = Result.as_ref().is_ok_and(|Each| Each.Passed());

	let mut Detail = Hosted::Stage::Detail::New(
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Always_Run,
	)
	.With_Changed(false)
	.With_Success(Success);

	if let Ok(Each) = &Result {
		let Digest = Hosted::Stage::Digest_Parts(&[
			&Each.Element_Readmes.to_string(),
			&Each.GitHub_Docs.to_string(),
			&Each.Links.to_string(),
			&Each.Counts.to_string(),
			&Each.Caches.to_string(),
			&Each.Failures.len().to_string(),
		]);

		Detail = Detail.With_Output(Digest);
	}

	let _ = ::Generator::Stage::Record(Stage, Owner, Measured, Detail);

	match Result {
		Ok(Outcome) if Outcome.Passed() => Ok(()),

		Ok(Outcome) => {
			Err(format!(
				"docs verification failed: {}",
				Outcome.Failures.join("; ")
			))
		},

		Err(Cause) => Err(Cause),
	}
}

/// Verify authored Element/GitHub docs links/counts and docs cache markers
/// without writing anything.
///
/// # Errors
///
/// Returns an error when the Element or GitHub docs directories cannot be read.
pub fn Verify(LandRoot: &Path) -> Result<Outcome, String> {
	let mut Out = Outcome::default();

	let Element_Root = LandRoot.join("Element");

	if let Err(Why) = std::fs::read_dir(&Element_Root) {
		return Err(format!("{}: {Why}", Element_Root.display()));
	}

	let mut Elements: Vec<String> =
		Hosted::Workspace::Element_Directories(LandRoot)
			.into_iter()
			.filter_map(|Path| {
				Path.file_name().map(|Each| Each.to_string_lossy().to_string())
			})
			.collect();

	Elements.sort();

	let mut Canonical: BBTreeMap<String, String> = BBTreeMap::new();

	for Name in &Elements {
		Canonical.insert(
			Name.clone(),
			format!("{}/{Name}", crate::Template::Run::Repository::Const),
		);
	}

	Canonical.insert(
		String::from("Land"),
		format!("{}/Land", crate::Template::Run::Repository::Const),
	);

	Canonical.insert(
		String::from("Editor"),
		String::from(crate::Template::Run::Repository::Editor),
	);

	Check_Element_Index(LandRoot, &Canonical, &mut Out);

	for Name in &Elements {
		let Path = Element_Root.join(Name).join("README.md");

		match Hosted::Scan::File::Text(&Path) {
			Ok(Text) => {
				Out.Element_Readmes += 1;

				let Definitions = Reference_Definitions(&Text);

				Check_Definitions(&Path, &Definitions, &Canonical, &mut Out);

				Check_Stale_Claims(&Path, &Text, &mut Out);

				Check_Source_Paths(LandRoot, &Path, &Text, &mut Out);

				Check_Relative_Links(LandRoot, &Path, &Text, &mut Out);

				for Required in ["Land", Name.as_str()] {
					match Definitions.get(Required) {
						Some(Url) => {
							Out.Links += 1;

							let Expected = Canonical.get(Required);

							if Expected.map(String::as_str)
								!= Some(Url.as_str())
							{
								Out.Failures.push(format!(
									"{}: reference link {Required} -> {Url}",
									Path.display()
								));
							}
						},

						None => {
							Out.Failures.push(format!(
								"{}: missing reference link {Required}",
								Path.display()
							))
						},
					}
				}
			},

			Err(Cause) => {
				Out.Failures.push(format!("{}: {Cause}", Path.display()))
			},
		}

		let Nested = Element_Root.join(Name).join("Documentation/GitHub");

		if Nested.is_dir() {
			let Nested_Paths =
				Hosted::Walk::FilesAnyResult::Fn(&Nested, &["md"])
					.map_err(|Why| format!("{}: {Why}", Nested.display()))?;

			for Path in &Nested_Paths {
				match Hosted::Scan::File::Text(Path) {
					Ok(Text) => {
						Out.GitHub_Docs += 1;

						Check_Stale_Claims(Path, &Text, &mut Out);

						Check_Source_Paths(LandRoot, Path, &Text, &mut Out);

						Check_Relative_Links(LandRoot, Path, &Text, &mut Out);
					},

					Err(Cause) => {
						Out.Failures
							.push(format!("{}: {Cause}", Path.display()))
					},
				}
			}
		}
	}

	let GitHub = LandRoot.join("Documentation/GitHub");

	let GitHub_Paths = Hosted::Walk::FilesAnyResult::Fn(&GitHub, &["md"])
		.map_err(|Why| format!("{}: {Why}", GitHub.display()))?;

	for Path in &GitHub_Paths {
		match Hosted::Scan::File::Text(Path) {
			Ok(Text) => {
				Out.GitHub_Docs += 1;

				let Definitions = Reference_Definitions(&Text);

				Check_Definitions(Path, &Definitions, &Canonical, &mut Out);

				Check_Counts(Path, &Text, Elements.len(), &mut Out);

				Check_Stale_Claims(Path, &Text, &mut Out);

				Check_Source_Paths(LandRoot, Path, &Text, &mut Out);

				Check_Relative_Links(LandRoot, Path, &Text, &mut Out);

				if Path.file_name().and_then(|Each| Each.to_str())
					== Some("VSCode-API-Coverage-Matrix.md")
				{
					match ::ToolsCore::CoverageMatrix::Verify_At(LandRoot, Path)
					{
						Ok(_) => Out.Counts += 1,

						Err(Cause) => {
							Out.Failures
								.push(format!("{}: {Cause}", Path.display()))
						},
					}
				}
			},

			Err(Cause) => {
				Out.Failures.push(format!("{}: {Cause}", Path.display()))
			},
		}
	}

	Check_Caches(LandRoot, &mut Out);

	Ok(Out)
}

fn Check_Element_Index(
	LandRoot: &Path,

	Canonical: &BBTreeMap<String, String>,

	Out: &mut Outcome,
) {
	let Path = LandRoot.join(crate::Template::Run::IndexFile::Const);

	let Text = match Hosted::Scan::File::Text(&Path) {
		Ok(Text) => Text,

		Err(Cause) => {
			Out.Failures.push(format!("{}: {Cause}", Path.display()));

			return;
		},
	};

	let mut Cards: Vec<(String, String)> = Vec::new();

	for Line in Text.lines() {
		let mut Rest = Line;

		while let Some(Start) = Rest.find("[**") {
			let After = &Rest[Start + 3..];

			let Some(Mid) = After.find("**](") else {
				break;
			};

			let Name = &After[..Mid];

			let Tail = &After[Mid + 4..];

			let Some(End) = Tail.find(')') else {
				break;
			};

			Cards.push((Name.to_string(), Tail[..End].to_string()));

			Rest = &Tail[End + 1..];
		}
	}

	Out.Counts += 1;

	if Cards.len() != crate::Template::Registry::Names.len() {
		Out.Failures.push(format!(
			"{}: card count {} != {} template Elements",
			Path.display(),
			Cards.len(),
			crate::Template::Registry::Names.len()
		));
	}

	for Name in crate::Template::Registry::Names {
		let Expected = Canonical.get(*Name);

		match Cards.iter().find(|(Card, _)| Card.as_str() == *Name) {
			Some((_, Url)) => {
				Out.Links += 1;

				if Expected.map(String::as_str) != Some(Url.as_str()) {
					Out.Failures.push(format!(
						"{}: card link {Name} -> {Url}",
						Path.display()
					));
				}
			},

			None => {
				Out.Failures.push(format!(
					"{}: missing card link {Name}",
					Path.display()
				))
			},
		}
	}

	Check_Stale_Claims(&Path, &Text, Out);

	let Definitions = Reference_Definitions(&Text);

	for (Name, Url) in Canonical {
		match Definitions.get(Name) {
			Some(Found) if Found == Url => Out.Links += 1,

			Some(Found) => {
				Out.Failures.push(format!(
					"{}: reference link {Name} -> {Found}",
					Path.display()
				))
			},

			None => {
				Out.Failures.push(format!(
					"{}: missing reference link {Name}",
					Path.display()
				))
			},
		}
	}
}

fn Check_Definitions(
	Path: &Path,

	Definitions: &BBTreeMap<String, String>,

	Canonical: &BBTreeMap<String, String>,

	Out: &mut Outcome,
) {
	for (Name, Url) in Definitions {
		let Some(Expected) = Canonical.get(Name) else {
			continue;
		};

		Out.Links += 1;

		if Expected != Url {
			Out.Failures.push(format!(
				"{}: reference link {Name} -> {Url} (expected {Expected})",
				Path.display()
			));
		}
	}
}

fn Reference_Definitions(Text: &str) -> BBTreeMap<String, String> {
	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix('[') else {
			continue;
		};

		let Some((Name, Url)) = Rest.split_once("]:") else {
			continue;
		};

		if Name.is_empty()
			|| Name.contains(']')
			|| Name.contains(' ')
			|| !Name
				.chars()
				.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		{
			continue;
		}

		let Some(Url) = Url.split_whitespace().next() else {
			continue;
		};

		Out.insert(Name.to_string(), Url.to_string());
	}

	Out
}

fn Check_Counts(Path: &Path, Text: &str, Expected: usize, Out: &mut Outcome) {
	for Line in Text.lines() {
		Check_Digits_Before(Path, Line, "-Element repository", Expected, Out);

		for Prefix in
			["comprises ", "built from ", "composed of ", "All ", "across the "]
		{
			Check_Digits_After(Path, Line, Prefix, " Elements", Expected, Out);
		}

		Check_Digits_After(Path, Line, "**", " Elements**", Expected, Out);

		Check_Digits_Before(Path, Line, " Elements:", Expected, Out);
	}
}

fn Check_Digits_Before(
	Path: &Path,

	Line: &str,

	Marker: &str,

	Expected: usize,

	Out: &mut Outcome,
) {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Marker) {
		let Before = &Rest[..At];

		let Digits: String = Before
			.chars()
			.rev()
			.take_while(|Each| Each.is_ascii_digit())
			.collect::<String>()
			.chars()
			.rev()
			.collect();

		if !Digits.is_empty() {
			Check_Number(Path, &Digits, Marker, Expected, Out);
		}

		Rest = &Rest[At + Marker.len()..];
	}
}

fn Check_Digits_After(
	Path: &Path,

	Line: &str,

	Prefix: &str,

	Suffix: &str,

	Expected: usize,

	Out: &mut Outcome,
) {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Prefix) {
		let After = &Rest[At + Prefix.len()..];

		let Digits: String =
			After.chars().take_while(|Each| Each.is_ascii_digit()).collect();

		if !Digits.is_empty() && After[Digits.len()..].starts_with(Suffix) {
			Check_Number(Path, &Digits, Suffix, Expected, Out);
		}

		Rest = &Rest[At + Prefix.len()..];
	}
}

fn Check_Number(
	Path: &Path,

	Digits: &str,

	Marker: &str,

	Expected: usize,

	Out: &mut Outcome,
) {
	Out.Counts += 1;

	match Digits.parse::<usize>() {
		Ok(Value) if Value == Expected => {},

		Ok(Value) => {
			Out.Failures.push(format!(
				"{}: count {Value} before `{Marker}` != {Expected}",
				Path.display()
			))
		},

		Err(_) => {
			Out.Failures.push(format!(
				"{}: unparsable count `{Digits}` before `{Marker}`",
				Path.display()
			))
		},
	}
}

fn Check_Stale_Claims(Path: &Path, Text: &str, Out: &mut Outcome) {
	Out.Counts += 1;

	for &Claim in Stale_Claims {
		if Text.contains(Claim) {
			Out.Failures.push(format!(
				"{}: stale metadata claim `{Claim}`",
				Path.display()
			));
		}
	}

	for &Symbol in Qualified_Codegen_Symbols {
		let mut Rest = Text;

		while let Some(At) = Rest.find(Symbol) {
			if !Rest[..At].ends_with("Generator::") {
				Out.Failures.push(format!(
					"{}: stale metadata claim `{Symbol}`",
					Path.display()
				));

				break;
			}

			Rest = &Rest[At + Symbol.len()..];
		}
	}
}

fn Check_Relative_Links(
	LandRoot: &Path,

	Path: &Path,

	Text: &str,

	Out: &mut Outcome,
) {
	Out.Counts += 1;

	let Doc_Dir = Path.parent().unwrap_or(Path);

	let mut Rest = Text;

	while let Some(At) = Rest.find("](") {
		let Tail = &Rest[At + 2..];

		let End = Tail.find(')').unwrap_or(Tail.len());

		let Raw = Tail[..End].trim();

		let Target = if let Some(Inner) = Raw.strip_prefix('<') {
			Inner.split('>').next().unwrap_or("")
		} else {
			Raw.split_whitespace().next().unwrap_or("")
		};

		Rest = &Tail[End.max(1)..];

		if Target.is_empty()
			|| Target.starts_with("http:")
			|| Target.starts_with("https:")
			|| Target.starts_with("mailto:")
			|| Target.starts_with("data:")
			|| Target.starts_with('#')
			|| Target.starts_with('/')
		{
			continue;
		}

		let Target = Target
			.split('#')
			.next()
			.unwrap_or("")
			.split('?')
			.next()
			.unwrap_or("");

		if Target.is_empty() {
			continue;
		}

		if !Doc_Dir.join(Target).exists() && !LandRoot.join(Target).exists() {
			Out.Failures.push(format!(
				"{}: missing relative link `{Target}`",
				Path.display()
			));
		}
	}

	for Line in Text.lines() {
		let Trimmed = Line.trim_start();

		let Some(Rest) = Trimmed.strip_prefix('[') else {
			continue;
		};

		let Some((Name, Target)) = Rest.split_once("]:") else {
			continue;
		};

		if Name.is_empty() || Name.contains(']') {
			continue;
		}

		let Raw = Target.trim();

		let Target = if let Some(Inner) = Raw.strip_prefix('<') {
			Inner.split('>').next().unwrap_or("")
		} else {
			Raw.split_whitespace().next().unwrap_or("")
		};

		if Target.is_empty()
			|| Target.starts_with("http:")
			|| Target.starts_with("https:")
			|| Target.starts_with("mailto:")
			|| Target.starts_with("data:")
			|| Target.starts_with('#')
			|| Target.starts_with('/')
		{
			continue;
		}

		let Target = Target
			.split('#')
			.next()
			.unwrap_or("")
			.split('?')
			.next()
			.unwrap_or("");

		if Target.is_empty() {
			continue;
		}

		if !Doc_Dir.join(Target).exists() && !LandRoot.join(Target).exists() {
			Out.Failures.push(format!(
				"{}: missing relative link `{Target}`",
				Path.display()
			));
		}
	}
}

fn Check_Source_Paths(
	LandRoot: &Path,

	Path: &Path,

	Text: &str,

	Out: &mut Outcome,
) {
	Out.Counts += 1;

	let Prefix = "Element/Maintain/";

	let mut Rest = Text;

	while let Some(Start) = Rest.find(Prefix) {
		let Tail = &Rest[Start..];

		let End = Tail
			.char_indices()
			.find(|(_, Each)| {
				!(Each.is_ascii_alphanumeric()
					|| matches!(Each, '_' | '.' | '/' | '-'))
			})
			.map(|(At, _)| At)
			.unwrap_or(Tail.len());

		let Token = Tail[..End].trim_end_matches(|Each| {
			matches!(Each, '.' | ',' | ';' | ':' | ')')
		});

		let After = Tail[End..].chars().next();

		Rest = &Tail[End.max(1)..];

		if After == Some('*')
			|| After == Some('<')
			|| After == Some('{')
			|| Token.contains('*')
			|| Token.contains('<')
			|| Token.contains('>')
			|| Token.contains('{')
			|| Token.contains('}')
			|| Token.contains("...")
			|| Token.starts_with("Element/Maintain/Target/")
		{
			continue;
		}

		if !LandRoot.join(Token).exists() {
			Out.Failures.push(format!(
				"{}: missing Maintain source path `{Token}`",
				Path.display()
			));
		}
	}

	let Element_Root = LandRoot.join("Element");

	if let Ok(Relative) = Path.strip_prefix(&Element_Root) {
		if let Some(std::path::Component::Normal(Element_Name)) =
			Relative.components().next()
		{
			let Element_Name = Element_Name.to_string_lossy().into_owned();

			let Owner_Root = Element_Root.join(&Element_Name);

			if Owner_Root.is_dir() && Element_Name != "Water" {
				Check_Relative_Source_Paths(
					&Owner_Root,
					&Element_Name,
					Path,
					Text,
					Out,
				);
			}
		}
	} else if Path.starts_with(&LandRoot.join("Documentation/GitHub")) {
		Check_Relative_Source_Paths(
			&Element_Root.join("Maintain"),
			"Maintain",
			Path,
			Text,
			Out,
		);
	}
}

fn Check_Relative_Source_Paths(
	Owner_Root: &Path,

	Element_Name: &str,

	Path: &Path,

	Text: &str,

	Out: &mut Outcome,
) {
	let Relative_Prefix = "Configuration/Source/";

	let mut Rest = Text;

	while let Some(Start) = Rest.find(Relative_Prefix) {
		let Before = Rest[..Start].chars().next_back();

		let Tail = &Rest[Start..];

		let End = Tail
			.char_indices()
			.find(|(_, Each)| {
				!(Each.is_ascii_alphanumeric()
					|| matches!(Each, '_' | '.' | '/' | '-'))
			})
			.map(|(At, _)| At)
			.unwrap_or(Tail.len());

		let Token = Tail[..End].trim_end_matches(|Each| {
			matches!(Each, '.' | ',' | ';' | ':' | ')')
		});

		let After = Tail[End..].chars().next();

		Rest = &Tail[End.max(1)..];

		if Before.map_or(false, |Each| {
			Each.is_ascii_alphanumeric()
				|| matches!(Each, '_' | '.' | '/' | '-')
		}) {
			continue;
		}

		if After == Some('*')
			|| After == Some('<')
			|| After == Some('{')
			|| Token.contains('*')
			|| Token.contains('<')
			|| Token.contains('>')
			|| Token.contains('{')
			|| Token.contains('}')
			|| Token.contains("...")
		{
			continue;
		}

		if !Owner_Root.join(Token).exists() {
			Out.Failures.push(format!(
				"{}: missing {Element_Name} source path `{Token}`",
				Path.display()
			));
		}
	}
}

fn Marker_At(
	Manager: &Hosted::Cache::Manager::Manager,

	Namespace: &str,

	Name: &str,
) -> Option<Hosted::Stage::Cache::Marker> {
	Manager
		.Entries()
		.into_iter()
		.find(|Each| Each.Namespace == Namespace && Each.Name == Name)
		.and_then(|Each| serde_json::from_value(Each.Payload).ok())
}

fn Check_Caches(LandRoot: &Path, Out: &mut Outcome) {
	if !Hosted::Cache::Enabled::Fn() {
		return;
	}

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	if let Some(Marker) = Marker_At(&Manager, "maintain-template", "index") {
		Out.Caches += 1;

		let Expected = crate::Template::Run::Fn::Input_Digest(LandRoot);

		if Marker.Input_Digest != Expected {
			Out.Failures.push(String::from(
				"template index cache stale: input digest mismatch",
			));
		} else {
			let At = ::TemplateCore::Stage::At(
				LandRoot,
				&LandRoot.join(crate::Template::Run::IndexFile::Const),
			);

			let Identity = ::TemplateCore::Stage::Identity(
				"index",
				&::TemplateCore::Stage::Input("index", &At, &Expected),
			);

			let Decision =
				::TemplateCore::Stage::Probe(LandRoot, &Manager, &Identity);

			if !Decision.Is_Hit() {
				Out.Failures.push(format!(
					"template index cache stale: {} ({})",
					Decision.Cache().As_Str(),
					Decision.Why().As_Str()
				));
			}
		}
	}

	let Manual_Dir = LandRoot.join(::Manual::Paths::Root);

	let Manual_Marker = Marker_At(&Manager, "maintain-manual", "render");

	if Manual_Dir.is_dir() || Manual_Marker.is_some() {
		match crate::Manual::Catalog::Fn(LandRoot).and_then(|Catalog| {
			let Json = ::Manual::JSON::Fn(&Catalog)?;

			let Digest = ::Manual::Pages::Input_Digest(&Catalog, &Json)?;

			Ok((Catalog, Digest))
		}) {
			Ok((Catalog, Expected)) => {
				let Index = Manual_Dir.join("index.json");

				if Index.is_file() {
					match std::fs::File::open(&Index).ok().and_then(|File| {
						serde_json::from_reader::<_, serde_json::Value>(
							std::io::BufReader::new(File),
						)
						.ok()
					}) {
						Some(Value) => {
							Out.Counts += 1;

							let Counts = Value.get("counts");

							for (Key, Actual) in [
								("flavors", Catalog.Flavors.len()),
								("icons", Catalog.Icons.len()),
								("presets", Catalog.Presets.len()),
								("profiles", Catalog.Profiles.len()),
								("shells", Catalog.Shells.len()),
							] {
								let Listed = Counts
									.and_then(|Each| Each.get(Key))
									.and_then(serde_json::Value::as_u64);

								if Listed != Some(Actual as u64) {
									Out.Failures.push(format!(
										"{}: count {Key} mismatch",
										Index.display()
									));
								}
							}
						},

						None => {
							Out.Failures.push(format!(
								"{}: unreadable or malformed JSON",
								Index.display()
							))
						},
					}
				}

				if let Some(Marker) = &Manual_Marker {
					Out.Caches += 1;

					if Marker.Input_Digest != Expected {
						Out.Failures.push(String::from(
							"manual tree cache stale: input digest mismatch",
						));
					} else {
						let Identity = Hosted::Stage::Cache::Identity::New(
							"maintain-manual",

							"render",

							::Manual::Run::Generator,
						)
						.With_Input(&Expected)
						.With_Configuration(
							&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
								("stage", "maintain-manual"),

								("root", ::Manual::Paths::Root),
							]),
						);

						let Decision = Hosted::Stage::Cache::Probe(
							&Manager,
							&Identity,
							|Outputs| {
								::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(LandRoot, Outputs)
							},
						);

						if !Decision.Is_Hit() {
							Out.Failures.push(format!(
								"manual tree cache stale: {} ({})",
								Decision.Cache().As_Str(),
								Decision.Why().As_Str()
							));
						}
					}
				}
			},

			Err(Cause) => Out.Failures.push(format!("manual docs: {Cause}")),
		}
	}

	let Matrix_Path = LandRoot.join(::ToolsCore::CoverageMatrix::MATRIX);

	if let Some(Marker) = Marker_At(&Manager, "maintain-coverage-matrix", "fix")
	{
		Out.Caches += 1;

		match ::ToolsCore::CoverageMatrix::Expected_Input_Digest(
			LandRoot,
			&Matrix_Path,
		) {
			Some(Expected) if Marker.Input_Digest == Expected => {
				let At = ::TemplateCore::Stage::At(LandRoot, &Matrix_Path);

				let Identity = Hosted::Stage::Cache::Identity::New(
					"maintain-coverage-matrix",
					"fix",
					::ToolsCore::CoverageMatrix::Generator,
				)
				.With_Input(&Expected)
				.With_Configuration(
					&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
						("stage", "maintain-coverage-matrix"),
						("path", At.as_str()),
					]),
				);

				let Decision = Hosted::Stage::Cache::Probe(
					&Manager,
					&Identity,
					|Outputs| {
						Hosted::Stage::Cache::Files_Current_At(
							LandRoot, Outputs,
						)
					},
				);

				if !Decision.Is_Hit() {
					Out.Failures.push(format!(
						"coverage matrix cache stale: {} ({})",
						Decision.Cache().As_Str(),
						Decision.Why().As_Str()
					));
				}
			},

			Some(_) => {
				Out.Failures.push(String::from(
					"coverage matrix cache stale: input digest mismatch",
				))
			},

			None => {
				Out.Failures.push(String::from(
					"coverage matrix cache stale: matrix unreadable",
				))
			},
		}
	}
}

// Canonical ConfigurationOutcome Container kind (`Body = Outcome`).
Common::Define_Notice_Kind!(
	OutcomeKind,
	"ConfigurationOutcome",
	Outcome,
	Columns = [
		"Element_Readmes",
		"GitHub_Docs",
		"Links",
		"Counts",
		"Caches",
		"Failures"
	]
);

/// Canonical Container row for one Outcome.
pub type OutcomeContainer = Common::Notice::Row<OutcomeKind>;

impl Outcome {
	/// Wraps this Outcome row as one canonical Container row.
	pub fn As_Container(&self) -> OutcomeContainer {
		OutcomeContainer::From_Body(
			format!("ConfigurationOutcome:{}", self.Element_Readmes),
			self.clone(),
		)
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
