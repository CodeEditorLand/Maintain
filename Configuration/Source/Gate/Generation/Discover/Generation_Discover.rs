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
/// source file under `Codegen/`), the `Build::Transaction::Mountain` pipeline,
/// the Water Emit module list and the Exchange custom dialect scan.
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
	let Implementation = LandRoot
		.join("Element/Maintain/Configuration/Source/Derive/Implementation.rs");

	if Implementation.is_file() {
		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:String::from("Maintain.Derive.Implementation"),
				Producer:String::from("Maintain Implementation"),
				Source:String::from(
					"Element/Maintain/Configuration/Source/Derive/Implementation.rs",
				),
			},
		);
	}

	// Maintain Build/Mountain: the emitter calls in the ordered pipeline.
	let Pipeline = LandRoot
		.join("Element/Maintain/Configuration/Source/Build/Mountain.rs");

	let Text = std::fs::read_to_string(&Pipeline).map_err(|Each| {
		format!("build mountain pipeline {}: {Each}", Pipeline.display())
	})?;

	let mut Seen_Mountain:BBTreeSet<String> = BBTreeSet::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with("//") {
			continue;
		}

		let Some(At) = Trimmed.find('(') else {
			continue;
		};

		let Name = Trimmed[..At].trim();

		if !(Name.starts_with("Emit")
			|| Name.starts_with("Settle")
			|| Name.starts_with("Prewarm")
			|| Name == "Configure_Tauri")

		{
			continue;
		}

		// Directive-only emitters (`Emit_Route_Features`, `Emit_Tiers`,
		// `Emit_Profile`, `Emit_Telemetry`) have no output file and no row.
		if Name.contains('_') && Name != "Configure_Tauri" {
			continue;
		}

		if !Name.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_')

		{
			continue;
		}

		let (ID, Source, Producer) = match Name {
			"PrewarmEnvironment" => {
				(
					"Maintain.Build.Mountain.Environment",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Config/Environment.rs",

					"Mountain Build",
				)
			},

			"EmitEditorModel" => {
				(
					"Maintain.Build.Mountain.EditorModel",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model.rs",

					"Mountain Build",
				)
			},

			"EmitTrackModel" => {
				(
					"Maintain.Build.Mountain.TrackModel",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Model.rs",

					"Mountain Build",
				)
			},

			"EmitCfgFlags" => {
				(
					"Maintain.Build.Mountain.Cfg",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Config/Cfg.rs",

					"Mountain Build",
				)
			},

			"EmitAgentDirectories" => {
				(
					"Maintain.Build.Mountain.Agent",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Agent/Fn.rs",

					"Mountain Build",
				)
			},

			"EmitConstants" => {
				(
					"Maintain.Build.Mountain.Constants",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Constants/Fn.rs",

					"Mountain Build",
				)
			},

			"EmitTauriConfig" => {
				(
					"Maintain.Build.Mountain.TauriConfig",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/TauriConfig/Fn.rs",

					"Mountain Build",
				)
			},

			"EmitLifecycle" => {
				(
					"Maintain.Build.Mountain.Lifecycle",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/Lifecycle/Fn.rs",

					"Mountain Build",
				)
			},

			"EmitEffectClaims" => {
				(
					"Maintain.Build.Mountain.EffectClaims",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/EffectClaims/Fn.rs",

					"Mountain Build",
				)
			},

			"EmitMainThreadOwnership" => {
				(
					"Maintain.Build.Mountain.MainThreadOwnership",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Fact/MainThreadOwnership/Fn.rs",

					"Mountain Build",
				)
			},

			"SettleExpandedRegistries" => {
				(
					"Maintain.Build.Mountain.ExpandedRegistries",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry.rs",

					"Model from Knowledge.redb",
				)
			},

			"SettleRegistries" => {
				(
					"Maintain.Build.Mountain.Registries",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Registry.rs",

					"Model from Knowledge.redb",
				)
			},

			"Configure_Tauri" => {
				(
					"Maintain.Build.Mountain.Tauri",

					"Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Configure_Tauri.rs",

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

	// Water Emit: the module list the Emit crate root declares.
	let Library = LandRoot.join("Element/Water/Emit/Source/Library.rs");

	let Text = std::fs::read_to_string(&Library).map_err(|Each| {
		format!("water emit library {}: {Each}", Library.display())
	})?;

	let mut Names:Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some(Rest) = Trimmed.strip_prefix("pub mod ") else {
			continue;
		};

		let Some(Name) = Rest.strip_suffix(';') else {
			continue;
		};

		Names.push(Name.trim().to_string());
	}

	// The Emit crate root now declares only category routers; read each
	// router's own `pub mod` list so every generator and helper is still
	// classified.
	for Router in ["Document", "Protocol", "Stage", "Surface"] {
		let RouterPath =
			LandRoot.join(format!("Element/Water/Emit/Source/{Router}.rs"));

		let RouterText =
			std::fs::read_to_string(&RouterPath).map_err(|Each| {
				format!("water emit router {}: {Each}", RouterPath.display())
			})?;

		for Line in RouterText.lines() {
			let Trimmed = Line.trim();

			let Some(Rest) = Trimmed.strip_prefix("pub mod ") else {
				continue;
			};

			let Some(Name) = Rest.strip_suffix(';') else {
				continue;
			};

			Names.push(Name.trim().to_string());
		}
	}

	for Name in Names {
		if matches!(
			Name.as_str(),

			"Document" | "Protocol" | "Stage" | "Surface"
		) {
			continue;
		}

		let Helper = matches!(
			Name.as_str(),

			"Escape"
				| "Gate"
				| "Readme"
				| "RPC"
				| "Route"
				| "Tables"
				| "Tree"
				| "Wind"
				| "Write"
		);

		if matches!(
			Name.as_str(),

			"Emit" | "Cocoon" | "Vine" | "SurfaceTree" | "Summary"
		) {
			let Producer = match Name.as_str() {
				"Summary" => "Emit::Summary::Write::Fn",

				_ => "Water",
			};

			let Source = match Name.as_str() {
				"Emit" => "Element/Water/Emit/Source/Stage/Emit.rs",

				"Cocoon" => "Element/Water/Emit/Source/Protocol/Cocoon.rs",

				"Vine" => "Element/Water/Emit/Source/Protocol/Vine.rs",

				"SurfaceTree" => {
					"Element/Water/Emit/Source/Surface/SurfaceTree.rs"
				},

				"Summary" => "Element/Water/Emit/Source/Document/Summary.rs",

				_ => unreachable!("generator names are classified above"),
			};

			Out.push(crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:format!("Water.Emit.{Name}"),
				Producer:Producer.to_string(),
				Source:Source.to_string(),
			});
		} else if !Helper {
			return Err(format!(
				"water emit module `{Name}` is not classified in the generation \
				 registry"
			));
		}
	}

	// Exchange: the catalog generator is discovered from the custom dialect
	// declarations (`DIALECT` in each Element's `Export.rs`/`Export.ts`).
	let mut Dialects = 0usize;

	let Entries = M!((std::fs::read_dir(LandRoot.join("Element"))) |> Context("exchange dialect scan"))?;

	for Entry in Entries.flatten() {
		if !Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false) {
			continue;
		}

		for Relative in [
			"Configuration/Source/Export.rs",

			"Configuration/Source/Runtime/Export.rs",

			"Source/Export.ts",

			"Source/Runtime/Export.ts",
		] {
			if let Ok(Source) =
				std::fs::read_to_string(Entry.path().join(Relative))

			{
				if Source.contains("DIALECT") {
					Dialects += 1;
				}
			}
		}
	}

	if Dialects > 0 {
		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:String::from("Exchange.Catalog"),
				Producer:String::from("Exchange::Catalog::Write"),
				Source:String::from(
					"Element/Exchange/Configuration/Source/Catalog.rs",
				),
			},
		);
	}

	// Exchange also projects the Maintain generation registry into its own
	// derived catalog; the generator exists when its source does.
	if LandRoot
		.join("Element/Exchange/Configuration/Source/Generation.rs")
		.is_file()

	{
		Out.push(
			crate::Gate::Generation::Discover::Generation_Discovered::Struct {
				ID:String::from("Exchange.Generation"),
				Producer:String::from("Exchange::Generation::Write"),
				Source:String::from(
					"Element/Exchange/Configuration/Source/Generation.rs",
				),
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

	let Base = "Element/Maintain/Configuration/Source/Codegen";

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

	Err(format!("codegen generator `{Name}` has no source file under `{Base}`"))
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
