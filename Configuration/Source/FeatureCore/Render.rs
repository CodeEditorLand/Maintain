//! # FeatureCore::Render: deterministic JSON, Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Core_JSON` / `Snapshot_JSON`: deterministic pretty JSON, newline
//!   terminated, of the core and one per-profile snapshot.
//! - `Render_Rust`: the generated runtime table
//!   (`Element/Mountain/Configuration/Generated/FeatureCore/Manifest.rs`):
//!   `SCHEMA`, `SnapshotFeature`, `FeatureDef`, `CapabilityDef`,
//!   `ProfileSnapshot`, `PROFILES`, `FEATURES`, `CAPABILITIES`, `Compiled`,
//!   `Profile`, `Current`. `PROFILES[].Features` carries the enabled features
//!   only; `FEATURES` carries every registry row.
//! - `Render_TS`: the generated per-profile defines projection
//!   (`Element/Sky/Source/Generated/FeatureCore/Defines.ts`).
//! - `Stamp` / `Certificate_JSON`: canonical `Land.Certificate/1` provenance
//!   (generator, regen, policy, input digests, output digests, invariants,
//!   gaps as findings, metadata) so the engine certificate and the committed
//!   artifact are one document.
//!
//! ## Limits
//!
//! - Text only; writes nothing. The engine writes artifacts.

use std::collections::BTreeMap;
use std::path::Path;

use super::{
	Contract,
	Model::{
		Core,
		FeatureDef,
		FeatureRow,
		FeatureSnapshot,
		Policy,
	},
	Resolve,
};

/// Digest of the core with `Digest` cleared (compact JSON, SHA-256).
///
/// # Errors
///
/// Returns a message when the core cannot be serialised.
pub fn Digest_Of(Core:&Core) -> Result<String, String> {
	let mut Copy = Core.clone();

	Copy.Digest.clear();

	let Text = serde_json::to_string(&Copy)
		.map_err(|Cause| format!("feature core digest: {Cause}"))?;

	Ok(Hosted::Digest::Bytes::Fn(Text.as_bytes()))
}

/// Pretty JSON of the core, newline-terminated.
///
/// # Errors
///
/// Returns a message when the core cannot be serialised.
pub fn Core_JSON(Core:&Core) -> Result<String, String> {
	let Text = serde_json::to_string_pretty(Core)
		.map_err(|Cause| format!("feature core json: {Cause}"))?;

	Ok(format!("{Text}\n"))
}

/// Pretty JSON of one profile snapshot, newline-terminated.
///
/// # Errors
///
/// Returns a message when the snapshot cannot be serialised.
pub fn Snapshot_JSON(Snapshot:&FeatureSnapshot) -> Result<String, String> {
	let Text = serde_json::to_string_pretty(Snapshot)
		.map_err(|Cause| format!("feature snapshot json: {Cause}"))?;

	Ok(format!("{Text}\n"))
}

/// A Rust string literal for deterministic generated text.
fn R(Text:&str) -> String {
	serde_json::to_string(Text).unwrap_or_else(|_| String::from("\"\""))
}

/// A `&'static [&'static str]` literal.
fn Array(Values:&[String]) -> String {
	let Items:Vec<String> = Values.iter().map(|Each| R(Each)).collect();

	format!("&[{}]", Items.join(", "))
}

/// A `&'static [(&'static str, &'static str)]` literal.
fn Pairs(Values:&BTreeMap<String, String>) -> String {
	let Items:Vec<String> = Values
		.iter()
		.map(|(Key, Value)| format!("({}, {})", R(Key), R(Value)))
		.collect();

	format!("&[{}]", Items.join(", "))
}

/// The `ReactorFeature` / `NonReactorFeature` Cargo-feature selectors of one
/// registry row.
fn Selectors(Row:&FeatureRow) -> (&'static str, &'static str) {
	if Resolve::Is_Reactor_Feature(Row) {
		(Row.ID, "")
	} else {
		("", Row.ID)
	}
}

/// Render the generated runtime Rust table.
pub fn Render_Rust(Core:&Core) -> String {
	let mut Features = String::new();

	for Def in &Core.Features {
		let (Reactor_Feature, Non_Reactor_Feature) = match Registry_Row(&Def.ID) {
			Some(Row) => Selectors(Row),

			None => ("", ""),
		};

		Features.push_str("\tFeatureDef {\n");
		Features.push_str(&format!("\t\tID:{},\n", R(&Def.ID)));
		Features.push_str(&format!("\t\tOwner:{},\n", R(&Def.Owner)));
		Features.push_str(&format!("\t\tDomain:{},\n", R(&Def.Domain)));
		Features.push_str(&format!(
			"\t\tStrategy:{},\n",
			R(Def.Strategy.Key())
		));
		Features.push_str(&format!(
			"\t\tReactorFeature:{},\n",
			R(Reactor_Feature)
		));
		Features.push_str(&format!(
			"\t\tNonReactorFeature:{},\n",
			R(Non_Reactor_Feature)
		));
		Features.push_str(&format!("\t\tProfiles:{},\n", Array(&Def.Profiles)));
		Features.push_str(&format!("\t\tFlavors:{},\n", Array(&Def.Flavors)));
		Features.push_str(&format!("\t\tSummary:{},\n", R(&Def.Summary)));
		Features.push_str("\t},\n");
	}

	let mut Capabilities = String::new();

	for Def in &Core.Capabilities {
		Capabilities.push_str("\tCapabilityDef {\n");
		Capabilities.push_str(&format!("\t\tID:{},\n", R(&Def.ID)));
		Capabilities.push_str(&format!("\t\tName:{},\n", R(&Def.Name)));
		Capabilities.push_str(&format!("\t\tDomain:{},\n", R(&Def.Domain)));
		Capabilities.push_str(&format!("\t\tDefault:{},\n", R(&Def.Default)));
		Capabilities.push_str(&format!("\t\tValues:{},\n", Array(&Def.Values)));
		Capabilities.push_str(&format!(
			"\t\tStrategy:{},\n",
			R(Def.Strategy.Key())
		));
		Capabilities.push_str("\t},\n");
	}

	let mut Profiles = String::new();

	for Snapshot in &Core.Profiles {
		Profiles.push_str("\tProfileSnapshot {\n");
		Profiles.push_str(&format!("\t\tName:{},\n", R(&Snapshot.Profile)));
		Profiles.push_str(&format!("\t\tBase:{},\n", R(&Snapshot.Base)));
		Profiles.push_str(&format!("\t\tFlavor:{},\n", R(&Snapshot.Flavor)));
		Profiles.push_str(&format!("\t\tShell:{},\n", R(&Snapshot.Shell)));
		Profiles.push_str(&format!(
			"\t\tWorkbench:{},\n",
			R(&Snapshot.Workbench)
		));
		Profiles.push_str(&format!(
			"\t\tExtensionHost:{},\n",
			R(&Snapshot.ExtensionHost)
		));
		Profiles.push_str(&format!(
			"\t\tTransport:{},\n",
			R(&Snapshot.Transport)
		));
		Profiles.push_str(&format!("\t\tReactor:{},\n", Snapshot.Reactor));
		Profiles.push_str(&format!(
			"\t\tCargoProfile:{},\n",
			R(&Snapshot.CargoProfile)
		));

		Profiles.push_str("\t\tFeatures:&[\n");

		for Feature in Snapshot.Features.iter().filter(|Each| Each.Enabled) {
			let (Reactor_Feature, Non_Reactor_Feature) =
				match Registry_Row(&Feature.ID) {
					Some(Row) => Selectors(Row),

					None => ("", ""),
				};

			Profiles.push_str("\t\t\tSnapshotFeature {\n");
			Profiles.push_str(&format!("\t\t\t\tID:{},\n", R(&Feature.ID)));
			Profiles.push_str(&format!(
				"\t\t\t\tOwner:{},\n",
				R(&Feature.Owner)
			));
			Profiles.push_str("\t\t\t\tEnabled:true,\n");
			Profiles.push_str("\t\t\t\tReachable:true,\n");
			Profiles.push_str(&format!(
				"\t\t\t\tStrategy:{},\n",
				R(Feature.Strategy.Key())
			));
			Profiles.push_str(&format!(
				"\t\t\t\tAvailability:{},\n",
				R(Feature.Availability.Key())
			));
			Profiles.push_str(&format!(
				"\t\t\t\tImplementation:{},\n",
				R(&Feature.Implementation)
			));
			Profiles.push_str(&format!(
				"\t\t\t\tReason:{},\n",
				R(&Feature.Reason)
			));
			Profiles.push_str(&format!(
				"\t\t\t\tReactorFeature:{},\n",
				R(Reactor_Feature)
			));
			Profiles.push_str(&format!(
				"\t\t\t\tNonReactorFeature:{},\n",
				R(Non_Reactor_Feature)
			));
			Profiles.push_str("\t\t\t},\n");
		}

		Profiles.push_str("\t\t],\n");
		Profiles.push_str(&format!(
			"\t\tCapabilities:{},\n",
			Pairs(&Snapshot.Capabilities)
		));
		Profiles.push_str(&format!(
			"\t\tDefines:{},\n",
			Pairs(&Snapshot.Defines)
		));
		Profiles.push_str(&format!(
			"\t\tCargoFeatures:{},\n",
			Array(&Snapshot.CargoFeatures)
		));
		Profiles.push_str("\t},\n");
	}

	let mut Compiled_Arms = String::new();

	for Def in Core.Features.iter().filter(|Each| Each.Owner == "Mountain")
	{
		let Feature = R(&Def.ID);

		Compiled_Arms.push_str(&crate::Render::Template::Fill(
			include_str!("Render/Compiled_Arm.template"),
			&[("FEATURE", Feature.as_str())],
		));
	}

	let mut Report_Order = String::new();

	for Name in super::Registry::REPORT_ORDER {
		Report_Order.push_str(&format!("\t{},\n", R(Name)));
	}

	let Classification = super::Model::Runtime_Classification;

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	let Profile_Count = Core.Profiles.len().to_string();

	let Feature_Count = Core.Features.len().to_string();

	let Capability_Count = Core.Capabilities.len().to_string();

	crate::Render::Template::Fill(
		include_str!("Render/Rust.template"),
		&[
			("CLASSIFICATION", Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("PROFILE_COUNT", Profile_Count.as_str()),
			("FEATURE_COUNT", Feature_Count.as_str()),
			("CAPABILITY_COUNT", Capability_Count.as_str()),
			("FEATURES", Features.as_str()),
			("CAPABILITIES", Capabilities.as_str()),
			("PROFILES", Profiles.as_str()),
			("COMPILED_ARMS", Compiled_Arms.as_str()),
			("REPORT_ORDER", Report_Order.as_str()),
		],
	)
}

/// Look up the registry row of one feature ID for selector projection.
fn Registry_Row(ID:&str) -> Option<&'static FeatureRow> {
	super::Registry::Find_Feature(ID)
}

/// Render the generated TypeScript defines projection.
pub fn Render_TS(Core:&Core) -> String {
	let mut Profile_Defines = String::new();

	for Snapshot in &Core.Profiles {
		let Items:Vec<String> = Snapshot
			.Defines
			.iter()
			.map(|(Key, Value)| format!("{}: {}", R(Key), R(Value)))
			.collect();

		Profile_Defines.push_str(&format!(
			"\t{}: {{ {} }},\n",
			R(&Snapshot.Profile),
			Items.join(", ")
		));
	}

	let mut Profile_Flavor = String::new();

	for Snapshot in &Core.Profiles {
		Profile_Flavor.push_str(&format!(
			"\t{}: {},\n",
			R(&Snapshot.Profile),
			R(&Snapshot.Flavor)
		));
	}

	let mut Profile_Reactor = String::new();

	for Snapshot in &Core.Profiles {
		Profile_Reactor.push_str(&format!(
			"\t{}: {},\n",
			R(&Snapshot.Profile),
			Snapshot.Reactor
		));
	}

	let Classification = super::Model::Runtime_Classification;

	let Schema_Text = Core.Schema.as_str();

	let Schema = R(&Core.Schema);

	let Profile_Count = Core.Profiles.len().to_string();

	let Feature_Count = Core.Features.len().to_string();

	crate::Render::Template::Fill(
		include_str!("Render/TypeScript.template"),
		&[
			("CLASSIFICATION", Classification),
			("SCHEMA_TEXT", Schema_Text),
			("SCHEMA", Schema.as_str()),
			("PROFILE_COUNT", Profile_Count.as_str()),
			("FEATURE_COUNT", Feature_Count.as_str()),
			("PROFILE_DEFINES", Profile_Defines.as_str()),
			("PROFILE_FLAVOR", Profile_Flavor.as_str()),
			("PROFILE_REACTOR", Profile_Reactor.as_str()),
		],
	)
}

/// Fill the canonical `Land.Certificate/1` provenance fields from the core.
pub fn Stamp(
	Input:&super::Derive::Input,
	Core:&Core,
	Certificate:&mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Certificate.Generator = String::from("Maintain FeatureCore");

	Certificate.Regen =
		String::from("cargo run -q -p Maintain -- FeatureCore");

	Certificate.Policy = String::from("CheckedIn");

	let Missing = |Path:&str| DigestRow {
		Path:Path.to_string(),

		Kind:String::from("Missing"),

		SHA256:String::new(),

		Bytes:0,

		Policy:String::new(),
	};

	let mut Inputs:Vec<DigestRow> = Vec::new();

	for Relative in Contract::FingerprintFiles {
		Inputs.push(
			DigestRow::From_File(&Input.Root, Relative)
				.unwrap_or_else(|_| Missing(Relative)),
		);
	}

	for Relative in Contract::FingerprintDirectories {
		let Files = Contract::Directory_Files(&Input.Root, Relative)
			.unwrap_or_default();

		for File in Files {
			Inputs.push(
				DigestRow::From_File(&Input.Root, &File)
					.unwrap_or_else(|_| Missing(&File)),
			);
		}
	}

	Certificate.Inputs = Inputs;

	let mut Outputs:Vec<DigestRow> = Vec::new();

	if let Ok(Text) = Core_JSON(Core) {
		Outputs.push(
			DigestRow::From_Text(
				&format!("{}/FeatureCore.json", Contract::ArtifactDirectory),
				&Text,
			)
			.With_Policy("CheckedIn"),
		);
	}

	Outputs.push(
		DigestRow::From_Text(Contract::RuntimeModule, &Render_Rust(Core))
			.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(Contract::DefinesModule, &Render_TS(Core))
			.With_Policy("CheckedIn"),
	);

	Certificate.Outputs = Outputs;

	Certificate.Invariants = Core
		.Invariants
		.iter()
		.map(|Each| Invariant {
			ID:Each.ID.clone(),

			Ok:Each.Ok,

			Detail:Each.Detail.clone(),
		})
		.collect();

	let mut Findings:Vec<Hosted::Derivation::Finding> = Vec::new();

	for Each in &Core.Gaps {
		let Finding = Hosted::Derivation::Finding::New(
			Contract::DomainID,
			Hosted::Derivation::Severity::Note,
			"feature-core-gap",
			Each.Detail.clone(),
			Some(Each.ID.as_str()),
		);

		if !Findings.contains(&Finding) {
			Findings.push(Finding);
		}
	}

	Certificate.Findings = Findings;

	let mut Metadata = BTreeMap::new();

	Metadata.insert(
		String::from("OutputSchema"),
		serde_json::Value::String(Contract::Version.to_string()),
	);

	Metadata.insert(
		String::from("Digest"),
		serde_json::Value::String(Core.Digest.clone()),
	);

	Metadata.insert(
		String::from("Classification"),
		serde_json::Value::String(Core.Classification.clone()),
	);

	Metadata.insert(String::from("Ok"), serde_json::Value::Bool(Core.Ok()));

	Metadata.insert(
		String::from("Counts"),
		serde_json::to_value(&Core.Counts).unwrap_or(serde_json::Value::Null),
	);

	Metadata.insert(
		String::from("Gaps"),
		serde_json::to_value(&Core.Gaps).unwrap_or(serde_json::Value::Null),
	);

	Certificate.Metadata = Metadata;
}

/// The canonical `Land.Certificate/1` certificate artifact for one derived
/// core.
///
/// # Errors
///
/// Returns a message when the input key cannot be computed or the certificate
/// cannot be serialised.
pub fn Certificate_JSON(Root:&Path, Core:&Core) -> Result<String, String> {
	let Input = super::Derive::Input::New(Root);

	let Key = Hosted::Derivation::Machine::New()
		.Key_Of::<super::Derive::Domain>(&Input)
		.map_err(|Why| format!("feature core certificate key: {Why}"))?;

	let mut Certificate = Hosted::Derivation::Certificate {
		Schema:Hosted::Certificate::Schema.to_string(),

		Machine:Hosted::Derivation::MachineVersion.to_string(),

		Domain:Contract::DomainID.to_string(),

		Generator:String::new(),

		Version:Contract::Version.to_string(),

		Input:Key.clone(),

		Key,

		Dependencies:Vec::new(),

		Stages:Vec::new(),

		Inputs:Vec::new(),

		Outputs:Vec::new(),

		Findings:Vec::new(),

		Invariants:Vec::new(),

		Regen:String::new(),

		Policy:String::new(),

		Metadata:BTreeMap::new(),
	};

	Stamp(&Input, Core, &mut Certificate);

	Hosted::Certificate::JSON(&Certificate)
		.map_err(|Cause| format!("feature core certificate: {Cause}"))
}

/// Whether one feature row uses a reactor policy (helper for renderers).
pub fn Is_Reactor_Policy(Policy:Policy) -> bool {
	matches!(Policy, Policy::Reactor | Policy::ReactorUmbrella)
}
