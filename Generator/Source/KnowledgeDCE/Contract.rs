//! # KnowledgeDCE::Contract: the paths, versions and constants of the DCE machine
//!
//! ## Contract
//!
//! - `MUST` hold the `knowledge-dce/5` machine version, the source paths the
//!   machine reads and the generated paths it owns, as constants.
//! - `MUST` hold the canonical certificate identity (`Domain_ID`,
//!   `Domain_Version`, `Generator`, `Regen`, `Policy`, `Output_Schema`) and
//!   `Fingerprint_Of`, the one Deriver fingerprint over the ingest digest map
//!   shared by `Derive::Fn` and `Derivation::KnowledgeDCE::Domain`.
//! - `MUST NOT` hold any parsing or decision logic; the other children own it.
//!
//! ## Limits
//!
//! - Paths are repository-relative and always forward-slashed; `Join` splits on
//!   `/` so the same spelling works on Windows and POSIX.
//!
//! Because: the digest chain keys every stage by these spellings, so changing
//! one path is one edit here and the certificate's `Inputs` stay aligned.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

/// Bump when a semantic change alters the emitted plan.
pub const MachineVersion: &str = "knowledge-dce/5";

/// Canonical certificate domain id (the shared Deriver domain id).
pub const Domain_ID: &str = "Maintain.KnowledgeDCE";

/// Canonical certificate domain version (equals the machine version).
pub const Domain_Version: &str = MachineVersion;

/// Generator name recorded in the canonical certificate.
pub const Generator: &str = "Maintain KnowledgeDCE";

/// Exact command that regenerates every output of this generator.
pub const Regen: &str = "cargo run -q -p Maintain -- KnowledgeDCE";

/// Commit policy recorded in the canonical certificate.
pub const Policy: &str = "CheckedIn";

/// Output schema tag of the DCE plan, recorded in certificate `Metadata`.
pub const Output_Schema: &str = "knowledge-dce/5";

/// The one Deriver fingerprint of the knowledge-DCE direct inputs.
///
/// Folds the domain id, the domain version and the sorted ingest digest map
/// (repository-relative paths and content digests); it deliberately carries no
/// absolute root, so the certificate key is checkout-independent.
pub fn Fingerprint_Of(
	Digests: &BBTreeMap<String, String>,
) -> Hosted::Derivation::Fingerprint {
	let mut Fp = Hosted::Derivation::Fingerprint::New();

	Fp.Text(Domain_ID);

	Fp.Text(Domain_Version);

	let _ = Fp.Serialize(Digests);

	Fp
}

/// Generated output directory, relative to the Land root.
pub const ArtifactDirectory: &str =
	Common::Profile::Layout::Build::GeneratedKnowledgeDCEDirectory::Const;

/// Generated Rust-side profile descriptors (96 profiles).
pub const ProfileDescriptorsSource: &str =
	Common::Profile::Layout::Build::GeneratedProfileDescriptorsFile::Const;

/// Generated resolved profile environments, one `<name>.toml` per profile.
pub const ProfileEnvDirectory: &str =
	Common::Profile::Layout::Build::GeneratedProfilesDirectory::Const;

/// Generated capability tier table (allowed values + defaults).
pub const TierTableSource: &str = "Element/Wind/Source/Utility/Tier.ts";

/// Generated channel route mirror (`ChannelRouteTier`, aliases, predicates).
pub const ChannelRouteMapSource: &str =
	"Element/Wind/Source/IPC/ChannelRouteMap.ts";

/// Generated channel registry row table.
pub const ChannelRegistrySource: &str =
	"Element/Wind/Source/IPC/Channel.Table.ts";

/// Authored Mountain-owned prefix pins (`new Set([...])`).
pub const MountainOwnedSource: &str = "Element/Wind/Source/Service/TauriMainProcessService/Tier/_IsMountainOwnedRoute.ts";

/// Authored shim-level union (`None | Proxy | Replace | Own | Preempt`).
pub const ShimLevelSource: &str = "Element/Wind/Source/Shim/Type/ShimLevel.ts";

/// Authored flavor overlay tier deltas.
pub const OverlaysSource: &str =
	"Element/Wind/Source/Configuration/Route/Value/Overlays.ts";

/// Shared define vocabulary (single source of truth for the TS mirror).
pub const DefineTableSource: &str =
	"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs";

/// Authored owner constant for the shared OTLP/HTTP endpoint default.
pub const DefaultPipeSource: &str =
	"Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Defaults/Default_Pipe.rs";

/// Generated Rest fact tree.
pub const FactsDirectory: &str = "Element/Rest/Generated/Fact";

/// Fact tables ingested as knowledge.
pub const FactTables: &[&str] =
	&["services", "consumers", "channels", "commands", "meta"];

/// Generated Wind helper consumed by Sky and `_ResolveTierForRoute.ts`.
pub const RouteDispatchGenerated: &str = "Element/Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch.ts";

/// Trees `ServiceGraph::Validate` reads; `Services` content-digests only the
/// files it actually parses (`.ts` under the editor `vs/`, bag-reader
/// `.ts/.tsx/.js/.mjs` under Sky/Wind, `.rs` under Mountain).
pub const ServiceGraphInputTrees: &[&str] = &[
	"Dependency/Microsoft/Dependency/Editor/src",
	"Element/Sky/Source",
	"Element/Wind/Source",
	"Element/Mountain/Configuration/Source",
];

/// Rest payload module `ServiceGraph` reads to discover accessor bag keys.
pub const ServiceGraphAccessorSource: &str = "Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts";

/// The Rust ServiceGraph identity folded into the services-stage cache key.
///
/// The JavaScript machine keyed the stage by the SHA-256 of
/// `Script/ServiceGraph.mjs`; the Rust machine keys it by this version instead.
/// Bump it when `crate::ServiceGraph` changes its output.
pub const ServiceGraphVersion: &str = "Maintain::ServiceGraph::Rust::2";

/// Dispatch values that resolve to a real host tier (not a storage layer).
pub const HostTiers: &[&str] =
	&["Mountain", "Node", "NodeDeferred", "WebSocket"];

/// Join a repository-relative, forward-slashed path onto the Land root.
pub fn Join(Root: &Path, Relative: &str) -> PathBuf {
	let mut Out = Root.to_path_buf();

	for Part in Relative.split('/') {
		if !Part.is_empty() {
			Out.push(Part);
		}
	}

	Out
}
