//! # Template::Docs::Verify: authored docs link/count and docs-cache verification
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<(), String>`: runs `Verify` under
//!   `Hosted::Stage::Measure`, emits one `Maintain.Documentation.Publish.Docs`
//!   Stage record (`Cache=Uncached`, `Why=Always_Run`, `Changed=false`,
//!   `Success=Passed`) through `Generator::Stage::Record`, and returns the
//!   joined failure causes on failure.
//! - `Verify(LandRoot) -> Result<Outcome, String>`: read-only checks:
//!   canonical Element link map from `Element/*` directories plus Land/Editor;
//!   `Element/README.md` card count/links against `Template::Registry`;
//!   authored Element README self/Land links; authored GitHub docs (including
//!   nested subdirectories under `Documentation/GitHub` and
//!   `Element/*/Documentation/GitHub`) known
//!   reference links and Element count mentions; removed projection/metadata
//!   claims (`Catalog::JSON`, `Catalog::Ledger_JSON`, `Catalog::Schema`,
//!   `Land.DerivationCatalog/1`, `Registry::JSON`, `Generator_Value`,
//!   `Ledger_Value`, `WorkspaceTopology::Render`/`Emit`, `Projection_Texts`,
//!   `Owner::Ownership_Inputs`, deleted
//!   `Element/Maintain/Generator/Source/Registry` and old Maintain leaf-crate
//!   paths such as `Codegen/Source`, `CodegenGenerator`, `Derive/Source/DTO`,
//!   `Configuration/Source/Build/Transaction/Mountain` and the moved
//!   `Configuration/Source/<Context>` paths, old ValidateModel and
//!   Dependency/ServiceGraph source paths and
//!   `Validate::{Report,Options,Repository,Parse}` symbols, plus stale symbol
//!   claims such as `Derive::DTO`, `Derive::Transport`,
//!   `Codegen::Product::Environment`, `Codegen::Output::Tier` and
//!   `Codegen::Contract`); every `Element/Maintain/`
//!   source path mentioned in authored docs must exist in the tree (globs and
//!   build outputs under `Element/Maintain/Target/` excluded), and relative
//!   `Configuration/Source/...` paths in `Element/Maintain/` docs must resolve
//!   under `Element/Maintain/`; GitHub coverage matrix derived
//!   counts through `Tools::CoverageMatrix::Verify_Path`; stale Template index,
//!   Manual tree and CoverageMatrix `--Fix` cache markers (input digest or
//!   recorded output mismatch) when the cache is enabled.
//! - `MUST` never write files or cache entries and never share or merge
//!   per-Element rustdoc target directories.

/// Semantic stage id of the docs verification record.
pub const Stage:&str = "Maintain.Documentation.Publish.Docs";

/// Source owner path recorded on the docs verification stage record.
pub const Owner:&str = "Element/Maintain/Configuration/Source/Template/Docs/Verify.rs";

/// Removed projection/metadata claims that authored docs must no longer make.
const Stale_Claims:&[&str] = &[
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
	"Codegen::Sync::Registry",
];

/// Result of one authored-docs verification pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Authored Element README files checked.
	pub Element_Readmes:usize,

	/// Authored GitHub Markdown files checked.
	pub GitHub_Docs:usize,

	/// Reference links checked against canonical URLs.
	pub Links:usize,

	/// Derived count checks performed.
	pub Counts:usize,

	/// Docs cache markers checked for staleness.
	pub Caches:usize,

	/// Every failure cause, in deterministic order.
	pub Failures:Vec<String>,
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
pub fn Fn(LandRoot:&Path) -> Result<(), String> {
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

		Ok(Outcome) => Err(format!(
			"docs verification failed: {}",
			Outcome.Failures.join("; ")
		)),

		Err(Cause) => Err(Cause),
	}
}

/// Verify authored Element/GitHub docs links/counts and docs cache markers
/// without writing anything.
///
/// # Errors
///
/// Returns an error when the Element or GitHub docs directories cannot be read.
pub fn Verify(LandRoot:&Path) -> Result<Outcome, String> {
	let mut Out = Outcome::default();

	let Element_Root = LandRoot.join("Element");

	let mut Elements:Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&Element_Root)
		.map_err(|Why| format!("{}: {Why}", Element_Root.display()))?
	{
		let Entry = Entry.map_err(|Why| format!("{}: {Why}", Element_Root.display()))?;

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.starts_with('.') || !Entry.path().is_dir() {
			continue;
		}

		Elements.push(Name);
	}

	Elements.sort();

	let mut Canonical:BBTreeMap<String, String> = BBTreeMap::new();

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
		String::from("https://GitHub.Com/DependencyCodeEditorLand/Editor"),
	);

	Check_Element_Index(LandRoot, &Canonical, &mut Out);

	for Name in &Elements {
		let Path = Element_Root.join(Name).join("README.md");

		match std::fs::read_to_string(&Path) {
			Ok(Text) => {
				Out.Element_Readmes += 1;

				let Definitions = Reference_Definitions(&Text);

				Check_Definitions(&Path, &Definitions, &Canonical, &mut Out);

				Check_Stale_Claims(&Path, &Text, &mut Out);

				Check_Source_Paths(LandRoot, &Path, &Text, &mut Out);

				for Required in ["Land", Name.as_str()] {
					match Definitions.get(Required) {
						Some(Url) => {
							Out.Links += 1;

							let Expected = Canonical.get(Required);

							if Expected.map(String::as_str) != Some(Url.as_str()) {
								Out.Failures.push(format!(
									"{}: reference link {Required} -> {Url}",
									Path.display()
								));
							}
						},

						None => Out.Failures.push(format!(
							"{}: missing reference link {Required}",
							Path.display()
						)),
					}
				}
			},

			Err(Cause) => Out.Failures.push(format!("{}: {Cause}", Path.display())),
		}

		let Nested = Element_Root.join(Name).join("Documentation/GitHub");

		if Nested.is_dir() {
			let mut Nested_Paths:Vec<std::path::PathBuf> = Vec::new();

			Collect_Markdown(&Nested, &mut Nested_Paths)?;

			Nested_Paths.sort();

			for Path in &Nested_Paths {
				match std::fs::read_to_string(Path) {
					Ok(Text) => {
						Out.GitHub_Docs += 1;

						Check_Stale_Claims(Path, &Text, &mut Out);

						Check_Source_Paths(LandRoot, Path, &Text, &mut Out);
					},

					Err(Cause) => Out.Failures
						.push(format!("{}: {Cause}", Path.display())),
				}
			}
		}
	}

	let GitHub = LandRoot.join("Documentation/GitHub");

	let mut GitHub_Paths:Vec<std::path::PathBuf> = Vec::new();

	Collect_Markdown(&GitHub, &mut GitHub_Paths)?;

	GitHub_Paths.sort();

	for Path in &GitHub_Paths {
		match std::fs::read_to_string(Path) {
			Ok(Text) => {
				Out.GitHub_Docs += 1;

				let Definitions = Reference_Definitions(&Text);

				Check_Definitions(Path, &Definitions, &Canonical, &mut Out);

				Check_Counts(Path, &Text, Elements.len(), &mut Out);

				Check_Stale_Claims(Path, &Text, &mut Out);

				Check_Source_Paths(LandRoot, Path, &Text, &mut Out);

				if Path.file_name().and_then(|Each| Each.to_str())
					== Some("VSCode-API-Coverage-Matrix.md")
				{
					match crate::Tools::CoverageMatrix::Verify_Path(Path) {
						Ok(_) => Out.Counts += 1,

						Err(Cause) => Out.Failures.push(format!(
							"{}: {Cause}",
							Path.display()
						)),
					}
				}
			},

			Err(Cause) => Out.Failures.push(format!("{}: {Cause}", Path.display())),
		}
	}

	Check_Caches(LandRoot, &mut Out);

	Ok(Out)
}

fn Collect_Markdown(
	Directory:&Path,

	Out:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory)
		.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

	let mut Paths:Vec<std::path::PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = Entry
			.map_err(|Why| format!("{}: {Why}", Directory.display()))?;

		Paths.push(Entry.path());
	}

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Collect_Markdown(&Path, Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("md") {
			Out.push(Path);
		}
	}

	Ok(())
}

fn Check_Element_Index(
	LandRoot:&Path,

	Canonical:&BBTreeMap<String, String>,

	Out:&mut Outcome,
) {
	let Path = LandRoot.join(crate::Template::Run::IndexFile::Const);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Text) => Text,

		Err(Cause) => {
			Out.Failures.push(format!("{}: {Cause}", Path.display()));

			return;
		},
	};

	let mut Cards:Vec<(String, String)> = Vec::new();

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

			None => Out.Failures.push(format!(
				"{}: missing card link {Name}",
				Path.display()
			)),
		}
	}

	Check_Stale_Claims(&Path, &Text, Out);

	let Definitions = Reference_Definitions(&Text);

	for (Name, Url) in Canonical {
		match Definitions.get(Name) {
			Some(Found) if Found == Url => Out.Links += 1,

			Some(Found) => Out.Failures.push(format!(
				"{}: reference link {Name} -> {Found}",
				Path.display()
			)),

			None => Out.Failures.push(format!(
				"{}: missing reference link {Name}",
				Path.display()
			)),
		}
	}
}

fn Check_Definitions(
	Path:&Path,

	Definitions:&BBTreeMap<String, String>,

	Canonical:&BBTreeMap<String, String>,

	Out:&mut Outcome,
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

fn Reference_Definitions(Text:&str) -> BBTreeMap<String, String> {
	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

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
			|| !Name.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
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

fn Check_Counts(Path:&Path, Text:&str, Expected:usize, Out:&mut Outcome) {
	for Line in Text.lines() {
		Check_Digits_Before(Path, Line, "-Element repository", Expected, Out);

		for Prefix in ["comprises ", "built from ", "composed of ", "All ", "across the "] {
			Check_Digits_After(Path, Line, Prefix, " Elements", Expected, Out);
		}

		Check_Digits_After(Path, Line, "**", " Elements**", Expected, Out);

		Check_Digits_Before(Path, Line, " Elements:", Expected, Out);
	}
}

fn Check_Digits_Before(
	Path:&Path,

	Line:&str,

	Marker:&str,

	Expected:usize,

	Out:&mut Outcome,
) {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Marker) {
		let Before = &Rest[..At];

		let Digits:String = Before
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
	Path:&Path,

	Line:&str,

	Prefix:&str,

	Suffix:&str,

	Expected:usize,

	Out:&mut Outcome,
) {
	let mut Rest = Line;

	while let Some(At) = Rest.find(Prefix) {
		let After = &Rest[At + Prefix.len()..];

		let Digits:String = After
			.chars()
			.take_while(|Each| Each.is_ascii_digit())
			.collect();

		if !Digits.is_empty() && After[Digits.len()..].starts_with(Suffix) {
			Check_Number(Path, &Digits, Suffix, Expected, Out);
		}

		Rest = &Rest[At + Prefix.len()..];
	}
}

fn Check_Number(
	Path:&Path,

	Digits:&str,

	Marker:&str,

	Expected:usize,

	Out:&mut Outcome,
) {
	Out.Counts += 1;

	match Digits.parse::<usize>() {
		Ok(Value) if Value == Expected => {},

		Ok(Value) => Out.Failures.push(format!(
			"{}: count {Value} before `{Marker}` != {Expected}",
			Path.display()
		)),

		Err(_) => Out.Failures.push(format!(
			"{}: unparsable count `{Digits}` before `{Marker}`",
			Path.display()
		)),
	}
}

fn Check_Stale_Claims(Path:&Path, Text:&str, Out:&mut Outcome) {
	Out.Counts += 1;

	for Claim in Stale_Claims {
		if Text.contains(Claim) {
			Out.Failures.push(format!(
				"{}: stale metadata claim `{Claim}`",
				Path.display()
			));
		}
	}
}

fn Check_Source_Paths(LandRoot:&Path, Path:&Path, Text:&str, Out:&mut Outcome) {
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

		let Token = Tail[..End]
			.trim_end_matches(|Each| matches!(Each, '.' | ',' | ';' | ':' | ')'));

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

	let Maintain_Root = LandRoot.join("Element/Maintain");

	if Path.starts_with(&Maintain_Root) {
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

			let Token = Tail[..End]
				.trim_end_matches(|Each| matches!(Each, '.' | ',' | ';' | ':' | ')'));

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

			if !Maintain_Root.join(Token).exists() {
				Out.Failures.push(format!(
					"{}: missing Maintain source path `{Token}`",
					Path.display()
				));
			}
		}
	}
}

fn Marker_At(
	Manager:&Hosted::Cache::Manager::Manager,

	Namespace:&str,

	Name:&str,
) -> Option<Hosted::Stage::Cache::Marker> {
	Manager
		.Entries()
		.into_iter()
		.find(|Each| Each.Namespace == Namespace && Each.Name == Name)
		.and_then(|Each| serde_json::from_value(Each.Payload).ok())
}

fn Check_Caches(LandRoot:&Path, Out:&mut Outcome) {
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
			let At = crate::Template::Stage::At(
				LandRoot,
				&LandRoot.join(crate::Template::Run::IndexFile::Const),
			);

			let Identity = crate::Template::Stage::Identity(
				"index",
				&crate::Template::Stage::Input("index", &At, &Expected),
			);

			let Decision = crate::Template::Stage::Probe(LandRoot, &Manager, &Identity);

			if !Decision.Is_Hit() {
				Out.Failures.push(format!(
					"template index cache stale: {} ({})",
					Decision.Cache().As_Str(),
					Decision.Why().As_Str()
				));
			}
		}
	}

	let Manual_Dir = LandRoot.join(crate::Manual::Paths::Root);

	let Manual_Marker = Marker_At(&Manager, "maintain-manual", "render");

	if Manual_Dir.is_dir() || Manual_Marker.is_some() {
		match crate::Manual::Catalog::Fn(LandRoot).and_then(|Catalog| {
			let Json = crate::Manual::JSON::Fn(&Catalog)?;

			let Digest = crate::Manual::Pages::Input_Digest(&Catalog, &Json)?;

			Ok((Catalog, Digest))
		}) {
			Ok((Catalog, Expected)) => {
				let Index = Manual_Dir.join("index.json");

				if Index.is_file() {
					match std::fs::read_to_string(&Index)
						.ok()
						.and_then(|Text| serde_json::from_str::<serde_json::Value>(&Text).ok())
					{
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

						None => Out.Failures.push(format!(
							"{}: unreadable or malformed JSON",
							Index.display()
						)),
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
							crate::Manual::Run::Generator,
						)
						.With_Input(&Expected)
						.With_Configuration(
							&::Generator::Provenance::Digest::Configuration_Digest(&[
								("stage", "maintain-manual"),
								("root", crate::Manual::Paths::Root),
							]),
						);

						let Decision = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
							::Generator::Provenance::Digest::Declared_Outputs_Current(LandRoot, Outputs)
						});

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

	let Matrix_Path = LandRoot.join(crate::Tools::CoverageMatrix::MATRIX);

	if let Some(Marker) = Marker_At(&Manager, "maintain-coverage-matrix", "fix") {
		Out.Caches += 1;

		match crate::Tools::CoverageMatrix::Expected_Input_Digest(LandRoot, &Matrix_Path) {
			Some(Expected) if Marker.Input_Digest == Expected => {
				let At = crate::Template::Stage::At(LandRoot, &Matrix_Path);

				let Identity = Hosted::Stage::Cache::Identity::New(
					"maintain-coverage-matrix",
					"fix",
					crate::Tools::CoverageMatrix::Generator,
				)
				.With_Input(&Expected)
				.With_Configuration(
					&::Generator::Provenance::Digest::Configuration_Digest(&[
						("stage", "maintain-coverage-matrix"),
						("path", At.as_str()),
					]),
				);

				let Decision = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					Hosted::Stage::Cache::Files_Current_At(LandRoot, Outputs)
				});

				if !Decision.Is_Hit() {
					Out.Failures.push(format!(
						"coverage matrix cache stale: {} ({})",
						Decision.Cache().As_Str(),
						Decision.Why().As_Str()
					));
				}
			},

			Some(_) => Out.Failures.push(String::from(
				"coverage matrix cache stale: input digest mismatch",
			)),

			None => Out.Failures.push(String::from(
				"coverage matrix cache stale: matrix unreadable",
			)),
		}
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
