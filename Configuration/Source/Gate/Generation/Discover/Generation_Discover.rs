//! # Gate::Generation::Discover::Generation_Discover: discover every generator, derivation artifact and build script the tree declares
//!
//! ## Contract
//!
//! - `Fn`: Discover every emitter the tree declares:
//!   `Registry::Codegen::Table::VerbTable::Operations::Const` (each resolved to its concrete
//!   source file under `Codegen/`), the `MountainComposition` pipeline
//!   emitters parsed from `Pipeline/Run.rs` with `syn` (a pipeline emitter is
//!   recognized whether it is called directly or wrapped inline in a
//!   `Timed(..., || ...)` closure; directive-only underscore emitters are
//!   skipped, and an unmapped or repeated emitter is refused), every catalog
//!   derivation row (`Section::Generators` rows resolve to their `Generator`
//!   row; `Section::Artifacts` rows resolve to their declared artifact family),
//!   every `Other_Artifacts()` family, and every Element Cargo build script
//!   (`build = "..."` in a workspace member manifest, read through the `toml`
//!   crate). The Exchange catalog and generation summaries are typed in-memory
//!   projections with no emitted artifact, so they have no generator row to
//!   discover.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.
//! - Pipeline emitters come from the parsed `syn` call tree and manifests from
//!   parsed TOML; no line scan decides a generator.

/// Discover every emitter the tree declares.
pub fn Fn(
	LandRoot:&Path,
) -> Result<
	Vec<crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered>,

	String,

>{
	let mut Out:Vec<
		crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered,

	> = Vec::new();

	// Maintain Codegen: the one `All::Operations` list the build and gate run.
	for &(Name, _Operation) in
		crate::Registry::Codegen::Table::VerbTable::Operations::Const.iter()
	{
		let Producer = match Name {
			"Contract" => String::from("Maintain"),

			_ => format!("Maintain Codegen {Name}"),
		};

		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
				ID:format!("Maintain.Codegen.{Name}"),
				Producer,
				Source:Codegen_Source(LandRoot, Name)?,
				Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Generator,
			},
		);
	}

	// Maintain Build/Mountain: the emitter calls in the ordered pipeline.
	let Pipeline = LandRoot.join(
		"Element/Mountain/Composition/Configuration/Source/Pipeline/Run.rs",
	);

	let Text = Hosted::Scan::File::Text(&Pipeline).map_err(|Each| {
		format!("build mountain pipeline {}: {Each}", Pipeline.display())
	})?;

	let Names = Pipeline_Emitters(&Text).map_err(|Why| {
		format!("build mountain pipeline {}: {Why}", Pipeline.display())
	})?;

	let mut Seen_Mountain: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Name in Names {
		let (ID, Source, Producer) = match Name.as_str() {

			"PrewarmEnvironment" => {
				(
					"Maintain.Build.Mountain.Environment",
					"Element/Mountain/Composition/Configuration/Source/Config/Environment.rs",
					"Mountain Build",
				)
			},

			"EmitEditorModel" => {
				(
					"Maintain.Build.Mountain.EditorModel",
					"Element/Mountain/Composition/Configuration/Source/Model.rs",
					"Mountain Build",
				)
			},

			"EmitTrackModel" => {
				(
					"Maintain.Build.Mountain.TrackModel",
					"Element/Mountain/Composition/Configuration/Source/Model.rs",
					"Mountain Build",
				)
			},

			"EmitCfgFlags" => {
				(
					"Maintain.Build.Mountain.Cfg",
					"Element/Mountain/Composition/Configuration/Source/Config/Cfg.rs",
					"Mountain Build",
				)
			},

			"EmitAgentDirectories" => {
				(
					"Maintain.Build.Mountain.Agent",
					"Element/Mountain/Composition/Configuration/Source/Fact/Agent/Fn.rs",
					"Mountain Build",
				)
			},

			"EmitConstants" => {
				(
					"Maintain.Build.Mountain.Constants",
					"Element/Mountain/Composition/Configuration/Source/Fact/Constants/Fn.rs",
					"Mountain Build",
				)
			},

			"EmitTauriConfig" => {
				(
					"Maintain.Build.Mountain.TauriConfig",
					"Element/Mountain/Composition/Configuration/Source/Fact/TauriConfig/Fn.rs",
					"Mountain Build",
				)
			},

			"EmitLifecycle" => {
				(
					"Maintain.Build.Mountain.Lifecycle",
					"Element/Mountain/Composition/Configuration/Source/Fact/Lifecycle/Fn.rs",
					"Mountain Build",
				)
			},

			"EmitCommands" => {
				(
					"Maintain.Build.Mountain.Commands",
					"Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",
					::MountainComposition::Fact::Commands::Producer,
				)
			},

			"SettleExpandedRegistries" => {
				(
					"Maintain.Build.Mountain.ExpandedRegistries",
					"Element/Mountain/Composition/Configuration/Source/Registry.rs",
					"Model from Knowledge.redb",
				)
			},

			"SettleRegistries" => {
				(
					"Maintain.Build.Mountain.Registries",
					"Element/Mountain/Composition/Configuration/Source/Registry.rs",
					"Model from Knowledge.redb",
				)
			},

			"Configure_Tauri" => {
				(
					"Maintain.Build.Mountain.Tauri",
					"Element/Mountain/Composition/Configuration/Source/Tauri/Configure_Tauri.rs",
					"Mountain Build",
				)
			},

			Other => {
				return Err(format!(
					"build mountain emitter `{Other}` is not in the generation \
					 registry"
				));
			},
		};

		if !Seen_Mountain.insert(ID.to_string()) {
			return Err(format!(
				"build mountain emitter `{Name}` appears twice in the pipeline"
			));
		}

		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
				ID:ID.to_string(),
				Producer:Producer.to_string(),
				Source:Source.to_string(),
				Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Generator,
			},
		);
	}

	// Catalog derivations and declared artifact families: every derivation row
	// resolves to either a Generator row or an Artifact family row.
	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		let Ledger = &Each.Ledger;

		if Ledger.ID.is_empty() {
			return Err(format!(
				"derivation `{}` has no resolved ledger row",
				Each.ID
			));
		}

		match Each.Section {
			::GeneratorRegistry::Ledger::Section::Enum::Artifacts => {
				Out.push(
					crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
						ID:Ledger.ID.to_string(),
						Producer:Ledger.Producer.to_string(),
						Source:Ledger.Source.to_string(),
						Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Artifact,
					},
				);
			},

			::GeneratorRegistry::Ledger::Section::Enum::Generators => {
				match Out.iter().find(|Found| {
					Found.ID.as_str() == Ledger.ID
						&& Found.Kind == crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Generator
				}) {
					Some(Found) => {
						if Found.Source.as_str() != Ledger.Source || Found.Producer.as_str() != Ledger.Producer {
							return Err(format!(
								"derivation `{}` ledger `{}` differs from the discovered generator source or producer",

								Each.ID,

								Ledger.ID
							));
						}
					},

					None => {
						Out.push(
							crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
								ID:Ledger.ID.to_string(),
								Producer:Ledger.Producer.to_string(),
								Source:Ledger.Source.to_string(),
								Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Generator,
							},
						);
					},
				}
			},
		}
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		let Ledger = &Each.Ledger;

		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
				ID:Ledger.ID.to_string(),
				Producer:Ledger.Producer.to_string(),
				Source:Ledger.Source.to_string(),
				Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Artifact,
			},
		);
	}

	// Element Cargo build scripts are discovered from the workspace member
	// manifests so every build-time emitter has one declared source.
	for Each in Build_Scripts(LandRoot)? {
		Out.push(Each);
	}

	Ok(Out)
}

/// Discover every Element workspace member Cargo build script from the parsed
/// workspace and package manifests.
fn Build_Scripts(
	LandRoot:&Path,
) -> Result<
	Vec<crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered>,

	String,

>{
	let Root = LandRoot.join("Cargo.toml");

	let Text = Hosted::Scan::File::Text(&Root).map_err(|Each| {
		format!("workspace manifest {}: {Each}", Root.display())
	})?;

	let Workspace = Parse::TOML::TOML::Fn(
		&Text,
		&format!("workspace manifest {}", Root.display()),
	)?;

	let Members: &[toml::Value] = Parse::TOML::Get_Path::Fn(
		&Workspace,
		&["workspace", "members"],
	)
	.and_then(toml::Value::as_array)
	.map(|Each| Each.as_slice())
	.unwrap_or(&[]);

	let mut Out = Vec::new();

	for Each in Members {
		let Some(Member) = Each.as_str() else {
			continue;
		};

		if !Member.starts_with("Element/") {
			continue;
		}

		let Manifest = LandRoot.join(Member).join("Cargo.toml");

		let Ok(Manifest_Text) = Hosted::Scan::File::Text(&Manifest) else {
			continue;
		};

		let Ok(Document) = Parse::TOML::TOML::Fn(
			&Manifest_Text,
			&format!("manifest {}", Manifest.display()),
		) else {
			continue;
		};

		let Some(Build) = Parse::TOML::Get_Path::Fn(
			&Document,
			&["package", "build"],
		)
		.and_then(toml::Value::as_str) else {
			continue;
		};

		let Source = format!("{Member}/{Build}");

		if !LandRoot.join(&Source).is_file() {
			return Err(format!(
				"build script `{Source}` declared by `{Member}/Cargo.toml` does not exist"
			));
		}

		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
				ID:format!("BuildScript.{}", Member.replace('/', ".")),
				Producer:String::from("Build Script"),
				Source,
				Kind:crate::Gate::Generation::Discover::Discover_Generation_Kind::Discover_Generation_Kind::Build_Script,
			},
		);
	}

	Ok(Out)
}

/// Resolve the actual source file of one `Registry::Codegen::Table::VerbTable::Operations::Const`
/// generator from the single `GeneratorRegistry::Generator::Generators::Fn()` ledger row that
/// owns its `Verb` link; discovery names that exact `Source` file and never a
/// hand-maintained Codegen* base-directory list.
fn Codegen_Source(
	LandRoot: &Path,

	Name: &'static str,
) -> Result<String, String> {
	let Row =
		::GeneratorRegistry::Generator::Find_Generator_By_Verb::Fn(Name).ok_or_else(|| {
			format!(
				"codegen generator `{Name}` has no GeneratorRegistry::Generators row"
			)
		})?;

	if !LandRoot.join(Row.Source).is_file() {
		return Err(format!(
			"codegen generator `{Name}` source `{}` does not exist",
			Row.Source
		));
	}

	Ok(Row.Source.to_string())
}

/// Emitter call names in one parsed Mountain pipeline source, in source order.
fn Pipeline_Emitters(Source: &str) -> Result<Vec<String>, String> {
	let File =
		syn::parse_file(Source).map_err(|Why| format!("parse error: {Why}"))?;

	let mut Collector = Pipeline_Calls { Names: Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &File);

	Ok(Collector.Names)
}

/// Every direct emitter call name in a parsed Rust file.
struct Pipeline_Calls {
	Names: Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Pipeline_Calls {
	fn visit_expr_call(&mut self, Node: &'ast syn::ExprCall) {
		if let syn::Expr::Path(Func) = &*Node.func {
			if let Some(Name) = Emitter_Name(&Func.path) {
				self.Names.push(Name);
			}
		}

		syn::visit::visit_expr_call(self, Node);
	}
}

/// Name the emitter a call path names, when it names one. Pipeline emitter
/// calls are bare single-segment paths (`EmitEditorModel`, `SettleRegistries`,
/// `PrewarmEnvironment`, `Configure_Tauri`); qualified calls, method calls and
/// directive-only underscore emitters return `None`.
fn Emitter_Name(Path: &syn::Path) -> Option<String> {
	if Path.leading_colon.is_some() || Path.segments.len() != 1 {
		return None;
	}

	let Segment = Path.segments.iter().next()?;

	if !matches!(&Segment.arguments, syn::PathArguments::None) {
		return None;
	}

	let Name = Segment.ident.to_string();

	if !(Name.starts_with("Emit")
		|| Name.starts_with("Settle")
		|| Name.starts_with("Prewarm")
		|| Name == "Configure_Tauri")
	{
		return None;
	}

	// Directive-only emitters (`Emit_Route_Features`, `Emit_Tiers`,
	// `Emit_Profile`, `Emit_Telemetry`) have no output file and no row.
	if Name.contains('_') && Name != "Configure_Tauri" {
		return None;
	}

	if !Name.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_') {
		return None;
	}

	Some(Name)
}

use std::path::Path;

use ::ValidateModel::Parse;
