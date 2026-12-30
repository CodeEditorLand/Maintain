//! # Gate::Generation::Discover::Generation_Discover: Discover every generator the tree declares:
//!
//! ## Contract
//!
//! - `Fn`: Discover every generator the tree declares:
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

/// Discover every generator the tree declares:
/// `Codegen::Engine::All::Operations::Const` (each resolved to its concrete
/// source file under `Codegen/`) and the `MountainComposition`
/// pipeline. A pipeline emitter is recognized whether it is called directly or
/// wrapped inline in a `Timed(..., || ...)` closure; directive-only underscore
/// emitters are skipped, and an unmapped or repeated emitter is refused. The
/// Exchange catalog and generation summaries are typed in-memory projections
/// with no emitted artifact, so they have no generator row to discover.
pub fn Fn(
	LandRoot:&Path,
) -> Result<
	Vec<crate::Gate::Generation::Discover::Generation_Discovered::Struct>,
	String,
> {
	let mut Out:Vec<
		crate::Gate::Generation::Discover::Generation_Discovered::Struct,
	> = Vec::new();

	// Maintain Codegen: the one `All::Operations` list the build and gate run.
	for &(Name, _Operation) in crate::Codegen::Engine::All::Operations::Const {
		let Producer = match Name {
			"Contract" => String::from("Maintain"),

			_ => format!("Maintain Codegen {Name}"),
		};

		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:format!("Maintain.Codegen.{Name}"),
				Producer,
				Source:Codegen_Source(LandRoot, Name)?,
			},
		);
	}

	// Maintain Derive: the static implementation-state snapshot emitter.
	let Implementation =
		LandRoot.join("Element/Maintain/Implementation/Source/Library.rs");

	if Implementation.is_file() {
		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:String::from("Maintain.Derive.Implementation"),
				Producer:String::from("Maintain Implementation"),
				Source:String::from(
					"Element/Maintain/Implementation/Source/Library.rs",
				),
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

	let mut Seen_Mountain:BBTreeSet<String> = BBTreeSet::new();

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

			"EmitEffectClaims" => {
				(
					"Maintain.Build.Mountain.EffectClaims",
					"Element/Mountain/Composition/Configuration/Source/Fact/EffectClaims/Fn.rs",
					"Mountain Build",
				)
			},

			"EmitCommands" => (
				"Maintain.Build.Mountain.Commands",
				"Element/Mountain/Composition/Configuration/Source/Fact/Commands/Fn.rs",
				::MountainComposition::Fact::Commands::Producer,
			),

			"EmitMainThreadOwnership" => {
				(
					"Maintain.Build.Mountain.MainThreadOwnership",
					"Element/Mountain/Composition/Configuration/Source/Fact/MainThreadOwnership/Fn.rs",
					"Mountain Build",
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
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:ID.to_string(),
				Producer:Producer.to_string(),
				Source:Source.to_string(),
			},
		);
	}

	Ok(Out)
}

/// Resolve the actual source file of one `Codegen::Engine::All::Operations`
/// generator. The ledger records the concrete leaf that owns the generator
/// (a `Generator/<Name>.rs`, `Generator/<Name>/Fn.rs`, `Output/<Name>.rs`,
/// `Engine/<Name>.rs` or `Codegen/<Name>.rs`); discovery must name that same
/// file, never a path that does not exist.
fn Codegen_Source(LandRoot:&Path, Name:&str) -> Result<String, String> {
	for Base in [
		"Element/Maintain/CodegenDiagnosticRegistry/Source",
		"Element/Maintain/CodegenDirectoryFence/Source",
		"Element/Maintain/CodegenEndpoint/Source",
		"Element/Maintain/CodegenEnvironmentDescriptor/Source",
		"Element/Maintain/CodegenEnvironmentRegistry/Source",
		"Element/Maintain/CodegenIdentity/Source",
		"Element/Maintain/CodegenLanguageFeatureSurface/Source",
		"Element/Maintain/CodegenMainThreadProtocol/Source",
		"Element/Maintain/CodegenObjectOwnership/Source",
		"Element/Maintain/CodegenPathLayout/Source",
		"Element/Maintain/CodegenProtocol/Source",
		"Element/Maintain/CodegenReverse/Source",
		"Element/Maintain/CodegenServices/Source",
		"Element/Maintain/CodegenSkyBridgeAdapters/Source",
		"Element/Maintain/CodegenSurface/Source",
		"Element/Maintain/CodegenTerminalRegistry/Source",
		"Element/Maintain/CodegenURISchemeRegistry/Source",
		"Element/Maintain/CodegenValueConverters/Source",
		"Element/Maintain/CodegenOutput/Source",
		"Element/Maintain/CodegenEngine/Source",
		"Element/Maintain/CodegenContract/Source",
		"Element/Maintain/CodegenDTO/Source",
		"Element/Maintain/CodegenDTOModel/Source",
		"Element/Maintain/CodegenTier/Source",
		"Element/Maintain/CodegenTransport/Source",
		"Element/Maintain/CodegenProduct/Source",
		"Element/Maintain/CodegenSync/Source",
	] {
		for Relative in [
			format!("Generator/{Name}/Fn.rs"),
			format!("Generator/{Name}/Run.rs"),
			format!("Generator/{Name}.rs"),
			format!("Output/{Name}.rs"),
			format!("Output/{Name}/Fn.rs"),
			format!("Engine/{Name}.rs"),
			format!("{Name}.rs"),
		] {
			let Candidate = format!("{Base}/{Relative}");

			if LandRoot.join(&Candidate).is_file() {
				return Ok(Candidate);
			}
		}
	}

	Err(format!(
		"codegen generator `{Name}` has no source file under the Codegen* leaf crates"
	))
}

/// Name the pipeline emitter a source line calls, when it calls one. A line
/// may invoke the emitter directly or wrap it inline in a `Timed(..., || ...)`
/// closure; the wrapped form's call follows the closure bars (and an optional
/// opening brace). Directive-only underscore emitters and non-emitter calls
/// return `None`.
fn Emitter_Name(Line:&str) -> Option<&str> {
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
