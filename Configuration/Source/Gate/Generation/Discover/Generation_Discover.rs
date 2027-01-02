//! # Gate::Generation::Discover::Generation_Discover: discover every generator, derivation artifact and build script the tree declares
//!
//! ## Contract
//!
//! - `Fn`: Discover every emitter the tree declares:
//!   `Codegen::Engine::All::Operations::Const` (each resolved to its concrete
//!   source file under `Codegen/`), the `MountainComposition` pipeline
//!   emitters, every catalog derivation row (`Section::Generators` rows resolve
//!   to their `Generator` row; `Section::Artifacts` rows resolve to their
//!   declared artifact family), every `Other_Artifacts()` family, and every
//!   Element Cargo build script (`build = "..."` in a workspace member
//!   manifest). A pipeline emitter is recognized whether it is called directly
//!   or wrapped inline in a `Timed(..., || ...)` closure; directive-only
//!   underscore emitters are skipped, and an unmapped or repeated emitter is
//!   refused. The Exchange catalog and generation summaries are typed in-memory
//!   projections with no emitted artifact, so they have no generator row to
//!   discover.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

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
		crate::Codegen::Engine::All::Operations::Const.iter()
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

	// Maintain Derive: the static implementation-state snapshot emitter.
	let Implementation =
		LandRoot.join("Element/Maintain/Implementation/Source/Library.rs");

	if Implementation.is_file() {
		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::DiscoverGeneration_Discovered {
				ID:String::from("Maintain.Derive.Implementation"),
				Producer:String::from("Maintain Implementation"),
				Source:String::from(
					"Element/Maintain/Implementation/Source/Library.rs",
				),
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

	let mut Seen_Mountain: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with("//") {
			continue;
		}

		let Some(Name) = Emitter_Name(Trimmed) else {
			continue;
		};

		let (ID, Source, Producer) = match Name {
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

/// Discover every Element workspace member Cargo build script.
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

	let mut Members: Vec<String> = Vec::new();

	let mut Inside = false;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if !Inside {
			if Trimmed.starts_with("members = [") {
				Inside = true;
			}

			continue;
		}

		if Trimmed.starts_with(']') {
			break;
		}

		let Some(Start) = Trimmed.find('"') else {
			continue;
		};

		let Rest = &Trimmed[Start + 1..];

		let Some(End) = Rest.find('"') else {
			continue;
		};

		let Member = &Rest[..End];

		if Member.starts_with("Element/") {
			Members.push(Member.to_string());
		}
	}

	let mut Out = Vec::new();

	for Member in Members {
		let Manifest = LandRoot.join(&Member).join("Cargo.toml");

		let Ok(Manifest_Text) = Hosted::Scan::File::Text(&Manifest) else {
			continue;
		};

		let mut Build: Option<String> = None;

		for Line in Manifest_Text.lines() {
			let Trimmed = Line.trim();

			if let Some(Rest) = Trimmed.strip_prefix("build = \"") {
				if let Some(End) = Rest.find('"') {
					Build = Some(Rest[..End].to_string());
				}
			}
		}

		let Some(Build) = Build else {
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

/// Resolve the actual source file of one `Codegen::Engine::All::Operations`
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

/// Name the pipeline emitter a source line calls, when it calls one. A line
/// may invoke the emitter directly or wrap it inline in a `Timed(..., || ...)`
/// closure; the wrapped form's call follows the closure bars (and an optional
/// opening brace). Directive-only underscore emitters and non-emitter calls
/// return `None`.
fn Emitter_Name(Line: &str) -> Option<&str> {
	let Candidate = match Line.strip_prefix("Timed(") {
		Some(Rest) => {
			let Closure = Rest.split_once("||")?.1.trim_start();

			Closure.strip_prefix('{').unwrap_or(Closure).trim_start()
		},

		None => Line,
	};

	let At = Candidate.find('(')?;

	let Name = Candidate[..At].trim();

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
