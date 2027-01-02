//! # FeatureMatrix::Derive: thin gate/knowledge view over the FeatureCore graph
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Matrix, String>`: derives the canonical `FeatureCore`
//!   once (`FeatureCore::Derive::Fn`) and joins only what FeatureCore does not
//!   own: Mountain's Cargo `cfg(feature)` gate counts (`Cargo::Read`) and the
//!   Rest fact knowledge counts (`Facts::Read`). It never re-resolves profiles,
//!   re-reads capability tables or re-expands feature requirements.
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain::FeatureMatrix`, version `feature-matrix/2`); `Artifacts` emits
//!   only the canonical `Certificate.json` (the typed view is in-memory; the
//!   canonical rows are `Maintain.FeatureCore` +
//!   `LibraryStore::Derived::FeatureGraph`).
//!
//! ## Limits
//!
//! - Does not write files itself; the engine's `Emit` writes the certificate.

use std::path::{Path, PathBuf};

use ::FeatureMatrix::Contract;

use super::{
	Matrix::{CountsRow, FeatureGateRow, KnowledgeRow, Matrix},
	Validate,
};

/// Input of the domain: the Land root.
#[derive(Clone, Debug)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// Derive the thin gate/knowledge view over the canonical FeatureCore graph.
///
/// # Errors
///
/// Returns a message naming the source when the canonical core, the Mountain
/// manifest or a fact table cannot be read.
pub fn Fn(Root: &Path) -> Result<Matrix, String> {
	Hosted::Scan::Cache::Bind(Root);

	let Core = crate::FeatureCore::Derive::Fn(Root)
		.map_err(|Each| format!("FeatureCore derive: {Each}"))?;

	let Manifest = ::FeatureMatrix::Cargo::Read(Root)?;

	let Knowledge = ::FeatureMatrix::Facts::Read(Root)?;

	let mut Features: Vec<FeatureGateRow> = Vec::new();

	for Def in Core.Features.iter().filter(|Each| Each.Owner == "Mountain") {
		let Name = Def.ID.as_str();

		let SelectedCount = Core
			.Profiles
			.iter()
			.filter(|Profile| {
				Profile.CargoFeatures.iter().any(|Feature| Feature == Name)
			})
			.count();

		let Category = match Name {
			"FeatureCore" => "CoreUmbrella",

			_ => Def.Policy.Category(),
		};

		Features.push(FeatureGateRow {
			Name: Name.to_string(),
			CfgRefs: Manifest.Refs(Name),
			SelectedCount,
			DefaultMember: Manifest.Default_Member(Name),
			UmbrellaMember: Manifest.Umbrella_Member(Name),
			Category: Category.to_string(),
		});
	}

	let (Invariants, Gaps) =
		Validate::Fn(&Core, &Features, &Manifest, &Knowledge);

	let KnowledgeRow = KnowledgeRow {
		Counts: Knowledge.Counts.clone(),

		ServicesBySide: Knowledge.ServicesBySide.clone(),

		ChannelsBySide: Knowledge.ChannelsBySide.clone(),

		CommandsBySide: Knowledge.CommandsBySide.clone(),
	};

	let Counts = CountsRow {
		Profiles: Core.Profiles.len(),

		Features: Features.len(),

		FeaturesSelected: Features
			.iter()
			.filter(|Each| Each.SelectedCount > 0)
			.count(),

		FeaturesOptIn: Features
			.iter()
			.filter(|Each| Each.Category == "OptIn")
			.count(),

		Capabilities: Core.Capabilities.len(),

		KnowledgeRows: Knowledge.Counts.values().sum(),
	};

	let mut Matrix = Matrix {
		Version: Contract::Version.to_string(),

		Domain: Contract::DomainID.to_string(),

		Features,

		Knowledge: KnowledgeRow,

		Invariants,

		Gaps,

		Counts,

		Digest: String::new(),
	};

	Matrix.Digest = super::Matrix::Digest_Of(&Matrix)?;

	Ok(Matrix)
}

/// The domain adapter for the shared `Hosted::Derivation` engine.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Matrix;

	const ID: &'static str = Contract::DomainID;

	const VERSION: &'static str = Contract::Version;

	fn Fingerprint(
		Input: &Self::Input,
	) -> Result<Hosted::Derivation::Fingerprint, Hosted::Derivation::Error>
	{
		use Hosted::Derivation::Incremental::Part;

		let mut Parts: Vec<Part> = Vec::new();

		Parts.push(Part::Text(Contract::DomainID));

		Parts.push(Part::Text(Contract::Version));

		for Relative in Contract::FingerprintFiles {
			Parts.push(Part::Labeled(
				*Relative,
				Contract::Join(&Input.Root, Relative),
			));
		}

		for Relative in Contract::FingerprintDirectories {
			let Files = crate::FeatureCore::Contract::Directory_Files(
				&Input.Root,
				Relative,
			)
			.map_err(|Cause| Hosted::Derivation::Error::Fn(Self::ID, Cause))?;

			Parts.push(Part::Text(Relative));

			for Rel in Files {
				let At = Contract::Join(&Input.Root, &Rel);

				Parts.push(Part::Labeled(Rel, At));
			}
		}

		let Store = Contract::Join(
			&Input.Root,
			Common::Profile::Layout::Build::StoreFile::Const,
		);

		let Store_Snapshot = Store::Foundation::Family::Snapshot::Fn(&Store)
			.map_err(|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("store snapshot: {Cause}"),
				)
			})?;

		for (Table, Family) in [
			("services", "Service"),
			("channels", "Channel"),
			("commands", "Command"),
			("extensionpoints", "ExtensionPoint"),
			("conditions", "Condition"),
			("keybindings", "Keybinding"),
			("menus", "Menu"),
			("surfaces", "Surface"),
			("proxies", "Proxy"),
			("statefamilies", "StateFamily"),
			("mined", "Mined"),
			("vscode-api", "VSCodeAPI"),
		] {
			let Digest = Store_Snapshot.Digest(Family).map_err(|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("store table {Table}: {Cause}"),
				)
			})?;

			Parts.push(Part::Text(Table));

			Parts.push(Part::Text(&Digest));
		}

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,
			Self::VERSION,
			&Input.Root.to_string_lossy(),
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Hosted::Derivation::Context,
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

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Provenance(
		Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		super::Matrix::Stamp(Input, Output, Certificate);
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		let Dir = Contract::Join(&Input.Root, Contract::ArtifactDirectory);

		let mut Out: Vec<Hosted::Derivation::Artifact> = Vec::new();

		if let Ok(Text) = super::Matrix::Certificate_JSON(&Input.Root, Output) {
			Out.push(Hosted::Derivation::Artifact {
				Path: Dir.join("Certificate.json"),
				Text,
			});
		}

		Out
	}
}
