//! # FeatureMatrix::Derive: derive the feature x capability x knowledge matrix
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Matrix, String>`: the pure derivation. Profiles and
//!   their canonical Cargo features come from
//!   `Template::Profiles::Resolve::All` (the same derivation the profile
//!   generator and `Gate::Profile_Matrix_Check` read); capability rows come
//!   from `Codegen::Output::Tier::Table::Capabilities`; tier/flag-derived
//!   features come from `Codegen::Output::Tier::CargoFeatures::Of`; knowledge
//!   counts come from the Rest fact tables; `Validate::Fn` owns invariants and
//!   gaps.
//! - `Domain` implements `Hosted::Derivation::Domain` so callers run
//!   `Hosted::Derivation::Machine::New().
//!   Derive::<FeatureMatrix::Derive::Domain>(
//!   &FeatureMatrix::Derive::Input::New(Root))` on the shared engine.
//! - `Artifacts` renders `.config/land/generated/feature-matrix/
//!   FeatureMatrix.json` and the canonical `Land.Certificate/1`
//!   `Certificate.json`; `Derive` stays pure and records every non-fatal gap as
//!   a `Note` finding through `Context::Finding`.
//! - `Provenance` stamps the same canonical fields (`Generator`, `Regen`,
//!   `Policy`, `Inputs`, `Outputs`, `Invariants`, `Metadata`) that
//!   `Matrix::Certificate_JSON` renders, so `Outcome.Certificate` and the
//!   committed certificate are one document.
//!
//! ## Limits
//!
//! - Does not write files itself; the engine's `Emit` writes artifacts.
//! - `Fingerprint` hashes the direct input files and directories listed in
//!   `Contract`; a change to a deeper authored config read by the reused
//!   profile resolver is covered by bumping `Contract::Version`.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use super::{
	Cargo::Manifest,
	Contract,
	Facts::Knowledge,
	Matrix::{
		CapabilityRow,
		CountsRow,
		FeatureRow,
		KnowledgeRow,
		Matrix,
		ProfileRow,
		SliceRow,
	},
	Validate,
};

/// Input of the domain: the Land root.
#[derive(Clone, Debug)]
pub struct Input {
	pub Root:PathBuf,
}

impl Input {
	pub fn New(Root:impl Into<PathBuf>) -> Self { Input { Root:Root.into() } }
}

/// Derive the feature/build-flag x VS Code knowledge matrix from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when a profile, manifest or fact table
/// cannot be read or resolved.
pub fn Fn(Root:&Path) -> Result<Matrix, String> {
	let Config =
		crate::Configuration::Load::Workspace::Fn(&Root.to_string_lossy())
			.map_err(|Each| format!("Land configuration: {Each}"))?;

	let Pairings = crate::Template::Profiles::Source::Fn(Root)
		.map_err(|Each| format!("route pairings: {Each}"))?;

	let Resolved =
		crate::Template::Profiles::Resolve::All(Root, &Config, &Pairings)
			.map_err(|Each| format!("route profiles: {Each}"))?;

	let Manifest = super::Cargo::Read(Root)?;

	let Knowledge = super::Facts::Read(Root)?;

	// The tier capabilities and tier/flag feature mapping are owned by the one
	// unified feature core; the matrix only projects them.
	let Capabilities = crate::FeatureCore::Registry::Capabilities();

	let mut Profiles:Vec<ProfileRow> = Vec::new();

	for Profile in &Resolved {
		let Derived:Vec<&'static str> =
			crate::FeatureCore::Registry::Tier_Feature_Of(|Key| {
				Profile.Environment.get(Key).map(String::as_str)
			});

		let mut Features = Profile.Features.clone();

		// Every flavor composes the unified `FeatureCore`. Expand its route
		// capabilities in the matrix projection so each `Route*` row records
		// the profiles that compile it; `RouteFeatures` remains the generated
		// runtime adapter naming the branches each flavor activates.
		if Features.iter().any(|Each| {
			Each.as_str()

				== crate::Build::Resolution::Route::Output::Features::Core_Feature
		}) {
			for Gate in crate::Build::Resolution::Route::Output::Features::Core_Route_Gates
			{
				if !Features.iter().any(|Each| Each.as_str() == Gate) {
					Features.push(Gate.to_string());
				}
			}
		}

		for Feature in &Derived {
			if !Features.iter().any(|Each| Each == Feature) {
				Features.push((*Feature).to_string());
			}
		}

		let mut Tiers:BTreeMap<String, String> = BTreeMap::new();

		for Capability in Capabilities {
			let Key = format!("Tier{}", Capability.Name);

			let Value = Profile
				.Environment
				.get(&Key)
				.cloned()
				.unwrap_or_else(|| Capability.Default.to_string());

			Tiers.insert(Capability.Name.to_string(), Value);
		}

		let Sides = Reachable_Sides(Profile);

		let Slice = SliceRow {
			Services:Knowledge.Slice("services", &Sides),

			Channels:Knowledge.Slice("channels", &Sides),

			Commands:Knowledge.Slice("commands", &Sides),
		};

		Profiles.push(ProfileRow {
			Name:Profile.Name.clone(),
			Base:Profile.Base.clone(),
			Preset:Profile.Preset.clone(),
			Shell:Profile.Shell.clone(),
			Workbench:Profile.Workbench.clone(),
			ExtensionHost:Profile.ExtensionHost.clone(),
			Transport:Profile.Transport.clone(),
			LandRoute:Profile.LandRoute.clone(),
			Variant:Profile.Variant.clone(),
			Product:Profile.Product.clone(),
			Flavor:Profile.Flavor.clone(),
			CargoProfile:Profile.Cargo_Profile.clone(),
			Reactor:Profile.Reactor,
			DevLog:Profile.DevLog,
			Icon:Profile.Icon.clone(),
			Features,
			RouteFeatures:Profile
				.Route_Features
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
			DerivedFeatures:Derived
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
			Tiers,
			Shim:Profile
				.Environment
				.get("TierShim")
				.cloned()
				.unwrap_or_else(|| "None".to_string()),
			ReachableSides:Sides
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
			Knowledge:Slice,
		});
	}

	// One effective-feature view per profile, expanded through the unified
	// core's `Requires` closure (`FeatureCore` -> five route gates,
	// `ReactorBackend` -> its umbrella members), so selection counts reflect
	// what Cargo actually compiles.
	let Effective:BTreeMap<String, Vec<String>> = Resolved
		.iter()
		.map(|Profile| {
			(
				Profile.Name.clone(),
				crate::FeatureCore::Resolve::Effective_Features(Profile),
			)
		})
		.collect();

	let mut Features:Vec<FeatureRow> = Vec::new();

	// Mountain's feature rows come from the one canonical registry; the
	// manifest still supplies the definition text and cfg-reference counts.
	for Core_Feature in crate::FeatureCore::Registry::Features()
		.iter()
		.filter(|Each| Each.Owner == "Mountain")
	{
		let Name = Core_Feature.ID;

		let Definition =
			Manifest.Features.get(Name).cloned().unwrap_or_default();

		let SelectedBy:Vec<String> = Profiles
			.iter()
			.filter(|Profile| {
				Effective
					.get(&Profile.Name)
					.map(|Each| Each.iter().any(|Feature| Feature == Name))
					.unwrap_or(false)
			})
			.map(|Profile| Profile.Name.clone())
			.collect();

		let CfgRefs = Manifest.Refs(Name);

		let DefaultMember = Manifest.Default_Member(Name);

		let UmbrellaMember = Manifest.Umbrella_Member(Name);

		let Category = match Name {
			"FeatureCore" => "CoreUmbrella",

			_ => Core_Feature.Policy.Category(),
		};

		Features.push(FeatureRow {
			Crate:"Mountain".to_string(),
			Name:Name.to_string(),
			Definition,
			CfgRefs,
			SelectedCount:SelectedBy.len(),
			SelectedBy,
			DefaultMember,
			UmbrellaMember,
			Category:Category.to_string(),
		});
	}

	let mut CapabilityRows:Vec<CapabilityRow> = Vec::new();

	for Capability in Capabilities {
		let ProfilesNonDefault:Vec<String> = Profiles
			.iter()
			.filter(|Profile| {
				Profile.Tiers.get(Capability.Name).map(String::as_str)
					!= Some(Capability.Default)
			})
			.map(|Profile| Profile.Name.clone())
			.collect();

		let Key = format!("Tier{}", Capability.Name);

		let CargoFeatures:Vec<String> =
			crate::FeatureCore::Registry::Tier_Feature_Rows()
				.iter()
				.filter(|Row| Row.Key == Key.as_str())
				.map(|Row| Row.Feature.to_string())
				.collect();

		CapabilityRows.push(CapabilityRow {
			Name:Capability.Name.to_string(),
			Default:Capability.Default.to_string(),
			Values:Capability
				.Values
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
			ProfilesNonDefault,
			Defines:vec![
				format!("__LandTier_{}__", Capability.Name),
				format!("import.meta.env.Tier{}", Capability.Name),
			],
			CargoFeatures,
		});
	}

	let (Invariants, Gaps) = Validate::Fn(
		&Profiles,
		&Features,
		&CapabilityRows,
		&Manifest,
		&Knowledge,
		Pairings.len() * 2,
	);

	let KnowledgeRow = KnowledgeRow {
		Counts:Knowledge.Counts.clone(),

		ServicesBySide:Knowledge.ServicesBySide.clone(),

		ChannelsBySide:Knowledge.ChannelsBySide.clone(),

		CommandsBySide:Knowledge.CommandsBySide.clone(),
	};

	let Counts = CountsRow {
		Profiles:Profiles.len(),

		Features:Features.len(),

		FeaturesSelected:Features
			.iter()
			.filter(|Each| Each.SelectedCount > 0)
			.count(),

		FeaturesOptIn:Features
			.iter()
			.filter(|Each| Each.Category == "OptIn")
			.count(),

		Capabilities:CapabilityRows.len(),

		KnowledgeRows:Knowledge.Counts.values().sum(),
	};

	let mut Matrix = Matrix {
		Version:Contract::Version.to_string(),

		Domain:Contract::DomainID.to_string(),

		Profiles,

		Features,

		Capabilities:CapabilityRows,

		Knowledge:KnowledgeRow,

		Invariants,

		Gaps,

		Counts,

		Digest:String::new(),
	};

	Matrix.Digest = super::Matrix::Digest_Of(&Matrix)?;

	Ok(Matrix)
}

/// Reachable knowledge sides of one profile; mirrors
/// `KnowledgeDCE::Decide::ReachableSidesOf`.
fn Reachable_Sides(
	Profile:&crate::Template::Profiles::Resolve::Resolved,
) -> Vec<&'static str> {
	let mut Sides:Vec<&'static str> = Vec::new();

	let Browser = Profile.Workbench != "None";

	let Node = ["CocoonNode", "ServerNode"]
		.contains(&Profile.ExtensionHost.as_str())
		|| Profile.Shell == "Node"
		|| ["Server", "RemoteWeb"].contains(&Profile.Workbench.as_str());

	if Browser {
		Sides.push("browser");
	}

	if Node {
		Sides.push("node");
	}

	Sides
}

/// The domain adapter for the shared `Hosted::Derivation` engine.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Matrix;

	const ID:&'static str = Contract::DomainID;

	const VERSION:&'static str = Contract::Version;

	fn Fingerprint(
		Input:&Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		use Hosted::Derivation::Incremental::Part;

		let mut Parts:Vec<Part> = Vec::new();

		Parts.push(Part::Text(Contract::DomainID));

		Parts.push(Part::Text(Contract::Version));

		for Relative in Contract::FingerprintFiles {
			Parts.push(Part::Labeled(
				*Relative,
				Contract::Join(&Input.Root, Relative),
			));
		}

		for Relative in Contract::FingerprintDirectories {
			let Files = Contract::Directory_Files(&Input.Root, Relative)
				.map_err(|Cause| {
					Hosted::Derivation::Error::Fn(Self::ID, Cause)
				})?;

			Parts.push(Part::Text(Relative));

			for Rel in Files {
				let At = Contract::Join(&Input.Root, &Rel);

				Parts.push(Part::Labeled(Rel, At));
			}
		}

		// Same ordered raw-byte parts as the previous `Text`/`Bytes` loop
		// (including the bare directory label before each directory's files),
		// now served through the shared opt-in metadata-validated base-key
		// cache and bounded parallel reads.
		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input:&Self::Input,

		Context:&Hosted::Derivation::Context,
	) -> Result<Self::Output, Hosted::Derivation::Error> {
		let Matrix = Fn(&Input.Root)
			.map_err(|Cause| Hosted::Derivation::Error::Fn(Self::ID, Cause))?;

		for Each in &Matrix.Gaps {
			Context.Finding(
				Hosted::Derivation::Severity::Note,
				"feature-matrix-gap",
				Each.Detail.as_str(),
				Some(Each.ID.as_str()),
			);
		}

		Ok(Matrix)
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		Input:&Self::Input,

		Output:&Self::Output,

		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		super::Matrix::Stamp(Input, Output, Certificate);
	}

	fn Artifacts(
		Input:&Self::Input,

		Output:&Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		let Dir = Contract::Join(&Input.Root, Contract::ArtifactDirectory);

		let mut Out:Vec<Hosted::Derivation::Artifact> = Vec::new();

		if let Ok(Text) = super::Matrix::JSON(Output) {
			Out.push(Hosted::Derivation::Artifact {
				Path:Dir.join("FeatureMatrix.json"),
				Text,
			});
		}

		if let Ok(Text) = super::Matrix::Certificate_JSON(&Input.Root, Output) {
			Out.push(Hosted::Derivation::Artifact {
				Path:Dir.join("Certificate.json"),
				Text,
			});
		}

		Out
	}
}
