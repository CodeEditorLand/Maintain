//! # FeatureCore::Derive: derive the unified feature core and its artifacts
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Core, String>`: the pure derivation: resolve every
//!   generated profile through `Resolve::All`, read the owning Cargo manifests
//!   for parity, project the registry rows to owned `FeatureDef` /
//!   `CapabilityDef`, run `Validate::Fn`, count, digest.
//! - `Domain` implements `Hosted::Derivation::Domain` (`Maintain.FeatureCore`,
//!   version `feature-core/4`) so the core runs on the shared
//!   `Hosted::Derivation::Machine`. `Artifacts` emits:
//!   - `.config/land/generated/feature-core/Certificate.json`
//!   - `Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs`
//!   - `Element/Sky/Source/Generated/FeatureCore/Defines.ts`
//!   - `Element/Common/TypeScript/Generated/FeatureCore/Capability.ts`
//!   - `Element/Common/TypeScript/Generated/FeatureCore/Runtime.ts`
//!   - `Element/Mountain/Configuration/Generated/FeatureCore/ProfileSurfaces.
//!     rs`
//!   - `Element/Common/TypeScript/Generated/FeatureCore/ProfileSurfaces.ts`
//! - `Graph::Rows` projects the canonical rows into typed `FeatureGraph` redb
//!   rows (published by `Graph::Publish` at the emit/build boundary); no
//!   internal JSON matrix or per-profile JSON snapshot is written.
//! - `Derive` stays pure and records every non-fatal gap as a `Note` finding.
//!
//! ## Limits
//!
//! - Does not write files itself; the engine's `Emit` writes artifacts.
//! - `Fingerprint` hashes the direct inputs listed in `Contract` (profile
//!   sources, the four owning manifests, the FeatureCore/DeriveTransport/Common
//!   Surface source trees) and the store family digests the SurfaceDescriptor
//!   projection reads (Service/Channel/Command/Proxy/Schema/Event/Surface/
//!   EffectClaim/VSCodeAPI/VSCodeDTSSurface).
//! - `Fn` requires the derived MainThreadProtocol rows in
//!   `Target/Knowledge.redb` (published by `Maintain Codegen
//!   MainThreadProtocol`); run `Maintain Build` or that codegen verb before
//!   standalone `Maintain FeatureCore` on a fresh store.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::{
	Model::{
		Capability_Def,
		Core,
		CountsRow,
		Feature_Def,
		FeatureSnapshot,
		GapRow,
		InvariantRow,
		Runtime_Classification,
	},
	Registry,
};

use super::{Contract, Render, Resolve, Validate};

/// Input of the domain: the Land root.
#[derive(Clone, Debug)]
pub struct Input {
	pub Root: PathBuf,
}

impl Input {
	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

/// Derive the unified feature core from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when a profile, manifest or
/// configuration cannot be read or resolved.
pub fn Fn(Root: &Path) -> Result<Core, String> {
	let Profiles: Vec<FeatureSnapshot> = Resolve::All(Root)?;

	let Manifests: BBTreeMap<String, Vec<String>> =
		Registry::Manifest::Read::Fn(Root)?;

	let Features = Registry::Feature::Features::Fn();

	let Capabilities = Registry::Capability::Capabilities::Fn();

	let (Invariants, Gaps): (Vec<InvariantRow>, Vec<GapRow>) =
		Validate::Fn(Features, Capabilities, &Profiles, &Manifests);

	let Native_Strategies: usize = Features
		.iter()
		.filter(|Each| Each.Strategy.Is_Native())
		.count()
		+ Capabilities.iter().filter(|Each| Each.Strategy.Is_Native()).count();

	let Upstream_Shim_Strategies: usize = Features
		.iter()
		.filter(|Each| {
			Each.Strategy
				== ::FeatureCore::Model::Strategy::UpstreamTypeScriptShim
		})
		.count()
		+ Capabilities
			.iter()
			.filter(|Each| {
				Each.Strategy
					== ::FeatureCore::Model::Strategy::UpstreamTypeScriptShim
			})
			.count();

	let Counts = CountsRow {
		Profiles: Profiles.len(),

		Features: Features.len(),

		Capabilities: Capabilities.len(),

		ReactorProfiles: Profiles.iter().filter(|Each| Each.Reactor).count(),

		EnabledFeatures: Profiles
			.iter()
			.map(|Each| Each.Features.iter().filter(|Row| Row.Enabled).count())
			.sum(),

		NativeStrategies: Native_Strategies,

		UpstreamShimStrategies: Upstream_Shim_Strategies,
	};

	let mut Core = Core {
		Schema: Contract::Schema.to_string(),

		Version: Contract::Version.to_string(),

		Domain: Contract::DomainID.to_string(),

		Classification: Runtime_Classification.to_string(),

		Features: Features.iter().map(Feature_Def).collect(),

		Capabilities: Capabilities.iter().map(Capability_Def).collect(),

		Profiles,

		Invariants,

		Gaps,

		Counts,

		Digest: String::new(),
	};

	Core.Invariants.push(super::Graph::Invariant(&Core));

	// Route-conditioned typed cells: every profile x registry capability, every
	// profile x registry feature and every profile x extension command path is
	// classified Stock/NativeGlue/Disabled with an owner and reason; an unknown
	// or missing cell is a gate failure.
	let Cell_Problems = super::RoutePolicy::Problems(&Core.Profiles);

	Core.Invariants.push(::FeatureCore::Model::InvariantRow {
		ID:String::from("route-conditioned-cells"),

		Ok:Cell_Problems.is_empty(),

		Detail:if Cell_Problems.is_empty() {
			format!(
				"{} profiles x {} capabilities, {} features and {} command paths classified",

				Core.Profiles.len(),

				Registry::Capability::Capabilities::Fn().len(),

				Registry::Feature::Features::Fn().len(),

				super::RoutePolicy::Command_Paths.len()
			)
		} else {
			Cell_Problems.join("; ")
		},
	});

	// The profile-parameterized Surface policy matrix is derived from the same
	// core rows plus the canonical SurfaceDescriptor projection; its invariants
	// join the core invariants so FeatureCoreCheck fails when a profile loses
	// canonical surface coverage.
	let Matrix = super::ProfileSurfaces::Matrix_Of(&Core, Root)?;

	for Row in Matrix.Invariants {
		Core.Invariants.push(Row);
	}

	Core.Digest = Render::Digest_Of::Fn(&Core)?;

	Ok(Core)
}

/// The domain adapter for the shared `Hosted::Derivation` engine.
pub struct Domain;

impl Hosted::Derivation::Domain for Domain {
	type Input = Input;

	type Output = Core;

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

		for Family in [
			"Service",
			"Channel",
			"Command",
			"Proxy",
			"Schema",
			"Event",
			"Surface",
			"EffectClaim",
			"EffectClaimSnapshot",
			"VSCodeAPI",
			"VSCodeDTSSurface",
		] {
			let Digest = Store_Snapshot.Digest(Family).map_err(|Cause| {
				Hosted::Derivation::Error::Fn(
					Self::ID,
					format!("store table {Family}: {Cause}"),
				)
			})?;

			Parts.push(Part::Text(Family));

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
		let Core = Fn(&Input.Root)
			.map_err(|Cause| Hosted::Derivation::Error::Fn(Self::ID, Cause))?;

		for Each in &Core.Gaps {
			Context.Finding(
				Hosted::Derivation::Severity::Note,
				"feature-core-gap",
				Each.Detail.as_str(),
				Some(Each.ID.as_str()),
			);
		}

		Ok(Core)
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
		Render::Stamp::Fn(Input, Output, Certificate);
	}

	fn Artifacts(
		Input: &Self::Input,

		Output: &Self::Output,
	) -> Vec<Hosted::Derivation::Artifact> {
		let Dir = Contract::Join(&Input.Root, Contract::ArtifactDirectory);

		let mut Out: Vec<Hosted::Derivation::Artifact> = Vec::new();

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(&Input.Root, Contract::RuntimeModule),

			Text: Render::Render_Rust::Fn(Output),
		});

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(&Input.Root, Contract::DefinesModule),

			Text: Render::Render_TS::Fn(Output),
		});

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(
				&Input.Root,
				Contract::CapabilityTypeScriptModule,
			),

			Text: Render::Render_Capability_TS::Fn(Output),
		});

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(
				&Input.Root,
				Contract::RuntimeTypeScriptModule,
			),

			Text: Render::Render_Runtime_TS::Fn(Output),
		});

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(&Input.Root, Contract::ServicePlanModule),

			Text: super::ServicePlan::Render_Rust(Output),
		});

		Out.push(Hosted::Derivation::Artifact {
			Path: Contract::Join(
				&Input.Root,
				Contract::ServicePlanTypeScriptModule,
			),

			Text: super::ServicePlan::Render_TS(Output),
		});

		if let Ok(Matrix) =
			super::ProfileSurfaces::Matrix_Of(Output, &Input.Root)
		{
			Out.push(Hosted::Derivation::Artifact {
				Path: Contract::Join(
					&Input.Root,
					Contract::ProfileSurfacesModule,
				),

				Text: super::ProfileSurfaces::Render_Rust(&Matrix),
			});

			Out.push(Hosted::Derivation::Artifact {
				Path: Contract::Join(
					&Input.Root,
					Contract::ProfileSurfacesTypeScriptModule,
				),

				Text: super::ProfileSurfaces::Render_TS(&Matrix),
			});
		}

		if let Ok(Text) = Render::Certificate_JSON::Fn(&Input.Root, Output) {
			Out.push(Hosted::Derivation::Artifact {
				Path: Dir.join("Certificate.json"),

				Text,
			});
		}

		Out
	}
}
