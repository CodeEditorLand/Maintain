//! # Implementation::Declared: the one declared input list of the implementation derivation
//!
//! ## Contract
//!
//! - `All() -> &'static [Input]`: every input the implementation-state
//!   derivation reads, in declaration order. Each entry carries its stable
//!   ledger/source id, repository-relative path, digest kind and the ledger
//!   `Source` kind when the entry is part of the ledger's `Sources` section.
//!   `Fn` reads its text inputs through `Read`/`Read_With_Path`, resolves every
//!   ledger `Source` path through `Path(ID)` and refuses a ledger `Sources` row
//!   that is not declared; no second path list exists.
//! - `Read(LandRoot, ID)` / `Read_With_Path(LandRoot, ID)`: read one declared
//!   text input (`File` through `Read::Read`, `Tree` through `Read::Tree`); an
//!   unknown id or a non-text input is refused.
//! - `Path(ID)`: the declared path of one input, for helpers that take a path
//!   (`Read::JSON`, `SurfaceFiles`).
//! - `Input_Digest(LandRoot, InFlight)`: SHA-256 over the declared input rows
//!   in declaration order, the canonical row digest of every logical Rest fact
//!   key (resolved through `Read::JSON::Digest` to its typed Store family
//!   table), the existence and content of every Common DTO family source
//!   resolved from the typed `DeriveDTO::DTO::Manifest::Family` owner, and the
//!   serialized `InFlight` overlay, and the `Target/Knowledge.redb#Derived*`
//!   surface, protocol and MainThreadProtocol row sections. File, tree,
//!   directory and derived-section rows are classified and hashed through
//!   `::Generator::Provenance::Digest::Declared::Input::Fn`.
//! - `Generator()`: the owner version identity read from the typed registry row
//!   `Maintain.Derive.Implementation` (`ID@Version@Schema`).
//! - `Identity(LandRoot, InFlight)`: the `Hosted::Stage::Cache::Identity` for
//!   the `Maintain.Implementation` publish stage: namespace
//!   `maintain-implementation`, name `publish`, the registry generator
//!   identity, the declared input digest and the stage configuration digest
//!   (`::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn` over the stage,
//!   section and relevant `LAND_*`/`LandBuild*` environment).
//!
//! ## Limits
//!
//! - Holds declarations only; derivation, output publication and cache probing
//!   stay with `Derive::Fn`, `Derive::Rows` and `Hosted::Stage::Cache`.
//! - Directory inputs cover helper scans whose content affects the derivation
//!   conservatively (surface file sets, handler file existence, DTO family
//!   source presence, the `DispatchMatch` companion tree); they do not add a
//!   second parser or scan.
//! - A logical Rest fact key names typed Store rows, never a file; its digest
//!   is the canonical family table digest read from one
//!   `Store::Foundation::Family::Snapshot`.
//! - The typed `DeriveReverse::Reverse::Fn` and
//!   `DeriveSkyChannel::SkyChannel::Rows` owners' scanned source roots and
//!   template are declared conservatively; the generated `ReverseRoutes.ts` and
//!   `SkyChannels.ts` remain declared evidence paths.

/// Digest and read kind of one declared input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// One repository-relative text file read through `Read::Read`.
	File,

	/// One module file plus its companion directory read through
	/// `Read::Tree`; the companion directory is a separate `Directory` entry.
	Tree,

	/// One repository-relative directory scanned by a helper.
	Directory,

	/// One legacy logical Rest fact key resolved to typed Store rows through
	/// `Read::JSON`.
	RestFact,
}

impl Kind {
	/// Canonical digest row label.
	pub fn As_Str(self) -> &'static str {
		match self {
			Kind::File => "file",

			Kind::Tree => "tree",

			Kind::Directory => "directory",

			Kind::RestFact => "rest-fact",
		}
	}
}

/// One declared input of the implementation derivation.
#[derive(Clone, Copy, Debug)]
pub struct Input {
	/// Stable declared-input id.
	pub ID: &'static str,

	/// Repository-relative path or logical Rest fact key.
	pub Path: &'static str,

	/// Digest and read kind.
	pub Kind: Kind,

	/// Ledger `Source` kind when this input is part of the ledger's `Sources`
	/// section; `None` for digest-only helper inputs.
	pub Source_Kind: Option<&'static str>,
}

/// Stage identity owned by this derivation.
pub const Stage: &str = "Maintain.Implementation";

/// Stage-cache namespace.
pub const Namespace: &str = "maintain-implementation";

/// Stage-cache slot name.
pub const Name: &str = "publish";

/// The one declared output section of the publish stage.
pub const Output: &str = "Target/Knowledge.redb#DerivedImplementationState";

/// Typed generation-registry source tree (the ledger's `Maintain.Generation`
/// source).
pub const Registry_Path: &str =
	"Element/Maintain/GeneratorRegistry/Source";

/// Surface-root directory for the VSCodeAPI manual tiles.
pub const VSCodeAPI_Directory: &str =
	"Element/Mountain/Configuration/Source/VSCodeAPI";

/// Surface-root directory for the ExtHostRPC manual tiles.
pub const ExtHostRPC_Directory: &str =
	"Element/Mountain/Configuration/Source/ExtHostRPC";

/// Surface-root directory for the VSCode source set.
pub const VSCode_Directory: &str =
	"Element/Mountain/Configuration/Source/VSCode";

/// Root of the Mountain IPC handler files checked for existence.
pub const Handler_Directory: &str =
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers";

/// Companion modules of the Common IPC channel registry.
pub const Channel_Modules_Directory: &str =
	"Element/Common/Configuration/Source/Workbench/IPC/Channel";

/// Mountain source tree scanned by the typed Reverse and SkyChannel owners.
pub const Mountain_Source_Directory: &str =
	"Element/Mountain/Configuration/Source";

/// Vine source tree scanned by the typed SkyChannel owner.
pub const Vine_Source_Directory: &str = "Element/Vine/Configuration/Source";

/// Sky source tree scanned by the typed SkyChannel owner.
pub const Sky_Source_Directory: &str = "Element/Sky/Source";

/// The compiled SkyChannels.ts template read by the typed SkyChannel owner.
pub const SkyChannel_Template_Path: &str =
	"Element/Maintain/CodegenSync/Source/Sync/SkyChannels.ts";

/// Typed DTO mapped-site manifest.
pub const DTO_Mapped_Path: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Mapped.rs";

/// Typed DTO pending-site manifest.
pub const DTO_Pending_Path: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Pending.rs";

/// Typed DTO allow-site manifest.
pub const DTO_Allow_Path: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Allow.rs";

/// Typed DTO output declaration manifest.
pub const DTO_Outputs_Path: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Outputs.rs";

/// Typed DTO family-manifest schema declaration.
pub const DTO_Family_Manifest_Path: &str =
	"Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family_Manifest.rs";

/// Every declared input of the implementation-state derivation, in
/// declaration order. The first entries are the ledger's `Sources` section in
/// its committed order; the remaining entries are digest-only helper inputs.
pub fn All() -> &'static [Input] { Inputs }

const Inputs: &[Input] = &[
	Input {
		ID: "Rest.Surfaces",

		Path: RestSurfaces,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Rest.Proxies",

		Path: RestProxies,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Rest.Services",

		Path: RestServices,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Rest.Channels",

		Path: RestChannels,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Rest.Events",

		Path: RestEvents,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Rest.Schemas",

		Path: RestSchemas,

		Kind: Kind::RestFact,

		Source_Kind: Some("RestFact"),
	},
	Input {
		ID: "Surface.Rows",

		Path: "Target/Knowledge.redb#DerivedSurface",

		Kind: Kind::File,

		Source_Kind: Some("DerivedRow"),
	},
	Input {
		ID: "Protocol.Rows",

		Path: "Target/Knowledge.redb#DerivedProtocol",

		Kind: Kind::File,

		Source_Kind: Some("DerivedRow"),
	},
	Input {
		ID: "Mountain.HandlerRegistry",

		Path: HandlerRegistry,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedRegistry"),
	},
	Input {
		ID: "Mountain.EffectClaims",

		Path: EffectClaims,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedTable"),
	},
	Input {
		ID: "Cocoon.ReverseRoutes",

		Path: ReverseRoutes,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedTable"),
	},
	Input {
		ID: "Common.SkyEvent",

		Path: SkyEvent,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Sky.SkyChannels",

		Path: SkyChannels,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedTable"),
	},
	Input {
		ID: "Common.Channel",

		Path: Channel,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Mountain.TrackModel",

		Path: TrackModel,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedTable"),
	},
	Input {
		ID: "Cocoon.Relay",

		Path: Relay,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Wind.SkyEvent",

		Path: WindSkyEvent,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedMirror"),
	},
	Input {
		ID: "Wind.Channel",

		Path: WindChannel,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedMirror"),
	},
	Input {
		ID: "Mountain.DispatchMatch",

		Path: DispatchMatch,

		Kind: Kind::Tree,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Store.Vocabulary",

		Path: StoreVocabulary,

		Kind: Kind::Tree,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Store.Vocabulary.Directory",

		Path: StoreVocabulary_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.Tile",

		Path: Tile,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Cocoon.ReversePolicy",

		Path: ReversePolicy,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Maintain.Generation",

		Path: Registry_Path,

		Kind: Kind::Directory,

		Source_Kind: Some("TypedRegistry"),
	},
	Input {
		ID: "Common.DTO",

		Path: CommonDTO,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Mountain.DTO",

		Path: MountainDTO,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Mountain.Transport.Manifest",

		Path: TransportManifest,

		Kind: Kind::File,

		Source_Kind: Some("GeneratedTable"),
	},
	Input {
		ID: "Route.VineRoute",

		Path: VineRoute,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Route.CocoonRoute",

		Path: CocoonRoute,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Route.WindRoute",

		Path: WindRoute,

		Kind: Kind::File,

		Source_Kind: Some("AuthoredTable"),
	},
	Input {
		ID: "Mountain.InvokeCommand",

		Path: InvokeCommand,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.RoutePresets",

		Path: RoutePresets,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.RouteProfiles",

		Path: "Element/Common/Configuration/Source/Domain/Route/Profiles.rs",

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.RouteOverlays",

		Path: "Element/Common/Configuration/Source/Domain/Route/Overlays.rs",

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.DispatchMatch.Directory",

		Path: DispatchMatch_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.HandlerFiles",

		Path: Handler_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.SurfaceFiles.VSCodeAPI",

		Path: VSCodeAPI_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.SurfaceFiles.ExtHostRPC",

		Path: ExtHostRPC_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.SurfaceFiles.VSCode",

		Path: VSCode_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Common.DTO.Mapped",

		Path: DTO_Mapped_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.DTO.Pending",

		Path: DTO_Pending_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.DTO.Allow",

		Path: DTO_Allow_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.DTO.Outputs",

		Path: DTO_Outputs_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.DTO.Family_Manifest",

		Path: DTO_Family_Manifest_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Common.Channel.Modules",

		Path: Channel_Modules_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Mountain.Source",

		Path: Mountain_Source_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Vine.Source",

		Path: Vine_Source_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "Sky.Source",

		Path: Sky_Source_Directory,

		Kind: Kind::Directory,

		Source_Kind: None,
	},
	Input {
		ID: "SkyChannel.Template",

		Path: SkyChannel_Template_Path,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Rest.Commands",

		Path: RestCommands,

		Kind: Kind::RestFact,

		Source_Kind: None,
	},
	Input {
		ID: "Transport.ChannelServer",

		Path: ChannelServer,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Transport.MainThreadProtocol",

		Path: MainThreadProtocol,

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Derived.Protocol",

		Path: "Target/Knowledge.redb#DerivedProtocol",

		Kind: Kind::File,

		Source_Kind: None,
	},
	Input {
		ID: "Derived.MainThreadProtocol",

		Path: "Target/Knowledge.redb#DerivedMainThreadProtocol",

		Kind: Kind::File,

		Source_Kind: None,
	},
];

/// Find one declared input by id.
fn Find(ID: &str) -> Result<&'static Input, String> {
	All()
		.iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("implementation: undeclared input `{ID}`"))
}

/// The declared path of one input, for helpers that take a path.
pub fn Path(ID: &str) -> Result<&'static str, String> {
	Find(ID).map(|Each| Each.Path)
}

/// Read one declared text input together with its declared path.
pub fn Read_With_Path(
	LandRoot: &Path,

	ID: &str,
) -> Result<(String, &'static str), String> {
	let Input = Find(ID)?;

	let Text = match Input.Kind {
		Kind::File => Read_Input(LandRoot, Input.Path)?,

		Kind::Tree => Tree_Input(LandRoot, Input.Path)?,

		Kind::Directory | Kind::RestFact => {
			return Err(format!(
				"implementation: declared input `{ID}` is not a text input"
			));
		},
	};

	Ok((Text, Input.Path))
}

/// Read one declared text input.
pub fn Read(LandRoot: &Path, ID: &str) -> Result<String, String> {
	Read_With_Path(LandRoot, ID).map(|(Text, _)| Text)
}

/// The owner version identity of the implementation derivation, read from the
/// typed generation registry.
pub fn Generator() -> Result<String, String> {
	let Row = ::GeneratorRegistry::Generator::Generators::Fn()
		.iter()
		.find(|Each| Each.ID == "Maintain.Derive.Implementation")
		.ok_or_else(|| {
			String::from(
				"implementation: registry row `Maintain.Derive.Implementation` is missing",
			)
		})?;

	Ok(format!("{}@{}@{}", Row.ID, Row.Version, Row.Schema))
}

/// The content identity of every declared input plus the in-flight overlay.
pub fn Input_Digest(
	LandRoot: &Path,

	InFlight: &[Flight],
) -> Result<String, String> {
	let Rest_Keys: Vec<&str> = All()
		.iter()
		.filter(|Each| Each.Kind == Kind::RestFact)
		.map(|Each| Each.Path)
		.collect();

	let Rest_Digests = Read_JSON_Digest(LandRoot, &Rest_Keys)?;

	let mut Parts: Vec<String> =
		vec![String::from("land.implementation-input/1")];

	for Each in All() {
		match Each.Kind {
			Kind::RestFact => {
				let Digest = Rest_Digests
					.iter()
					.find(|(Key, _)| Key.as_str() == Each.Path)
					.map(|(_, Digest)| Digest.as_str())
					.ok_or_else(|| {
						format!(
							"implementation: declared Rest fact `{}` has no row digest",
							Each.Path
						)
					})?;

				Parts.push(format!(
					"{}\t{}\t{}\t{}\t{}",
					Each.ID,
					Each.Kind.As_Str(),
					Each.Source_Kind.unwrap_or(""),
					Each.Path,
					Digest
				));
			},

			Kind::File | Kind::Tree | Kind::Directory => {
				let Row =
					::Generator::Provenance::Digest::Declared::Input::Fn(LandRoot, Each.Path);

				Parts.push(format!(
					"{}\t{}\t{}\t{}\t{}\t{}\t{}",
					Each.ID,
					Each.Kind.As_Str(),
					Each.Source_Kind.unwrap_or(""),
					Row.Path,
					Row.Kind,
					Row.SHA256,
					Row.Bytes
				));
			},
		}
	}

	// The Common DTO family source files are owned by the typed DTO family
	// manifest; resolve each family's declared source through that owner and
	// digest its existence and content instead of repeating the family list.
	for Family in ::DeriveDTO::DTO::Manifest::Family::Const {
		let Row =
			::Generator::Provenance::Digest::Declared::Input::Fn(LandRoot, Family.Source);

		Parts.push(format!(
			"dto-family-source\t{}\t{}\t{}\t{}\t{}",
			Family.Name, Family.Source, Row.Kind, Row.SHA256, Row.Bytes
		));
	}

	let In_Flight = serde_json::to_string(InFlight)
		.map_err(|Why| format!("implementation: in-flight overlay: {Why}"))?;

	Parts.push(format!("in-flight\t{In_Flight}"));

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Ok(Hosted::Stage::Digest_Parts(&Refs))
}

/// The stage-cache identity of one publish run.
pub fn Identity(
	LandRoot: &Path,

	InFlight: &[Flight],
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Input_Digest = Input_Digest(LandRoot, InFlight)?;

	let Generator = Generator()?;

	let Configuration =
		::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", "maintain-implementation-publish"),
			("section", Output),
		]);

	Ok(Hosted::Stage::Cache::Identity::New(Namespace, Name, &Generator)
		.With_Input(&Input_Digest)
		.With_Configuration(&Configuration))
}

/// Validates one Input row: ID is required.
pub fn Validate_Input(Body: &Input) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from("ImplementationInput: ID is required"));
	}

	Ok(())
}

// Canonical ImplementationInput Container kind (`Body = Input`).
Carrier::Define_Container_Kind!(
	InputKind,
	"ImplementationInput",
	Input,
	Columns = ["ID", "Path", "Kind", "Source_Kind"],
	Validate = Validate_Input
);

/// Canonical Container row for one Input.
pub type InputContainer = Carrier::Row<InputKind>;

impl Input {
	/// Wraps this Input row as one canonical Container row.
	pub fn As_Container(&self) -> InputContainer {
		InputContainer::From_Body(
			format!("ImplementationInput:{}", self.ID),
			self.clone(),
		)
	}
}

use std::path::Path;

use ::DeriveImplementation::Implementation::Path::{
	Cocoon::{
		CocoonRoute::Const as CocoonRoute,
		Relay::Const as Relay,
		ReversePolicy::Const as ReversePolicy,
		ReverseRoutes::Const as ReverseRoutes,
	},
	Common::{
		Channel::Const as Channel,
		CommonDTO::Const as CommonDTO,
		SkyChannels::Const as SkyChannels,
		SkyEvent::Const as SkyEvent,
		StoreVocabulary::Const as StoreVocabulary,
		StoreVocabularyDirectory::Const as StoreVocabulary_Directory,
	},
	Maintain::MountainDTO::Const as MountainDTO,
	Mountain::{
		DispatchMatch::{
			Const as DispatchMatch,
			Directory as DispatchMatch_Directory,
		},
		EffectClaims::Const as EffectClaims,
		HandlerRegistry::Const as HandlerRegistry,
		InvokeCommand::Const as InvokeCommand,
		RoutePresets::Const as RoutePresets,
		Tile::Const as Tile,
		TrackModel::Const as TrackModel,
		TransportManifest::Const as TransportManifest,
	},
	Rest::{
		RestChannels::Const as RestChannels,
		RestCommands::Const as RestCommands,
		RestEvents::Const as RestEvents,
		RestProxies::Const as RestProxies,
		RestSchemas::Const as RestSchemas,
		RestServices::Const as RestServices,
		RestSurfaces::Const as RestSurfaces,
	},
	Routes::{
		VineRoute::Const as VineRoute,
		WindChannel::Table as WindChannel,
		WindRoute::Const as WindRoute,
		WindSkyEvent::Const as WindSkyEvent,
	},
};
use ::DeriveTransport::Transport::{
	Extract::Path::ChannelServer::Const as ChannelServer,
	Path::MainThreadProtocolPath::Const as MainThreadProtocol,
};

use crate::{
	Read::{
		JSON::Digest as Read_JSON_Digest,
		Read::Fn as Read_Input,
		Tree::Fn as Tree_Input,
	},
	Record::State::Flight::StateFlight as Flight,
};
