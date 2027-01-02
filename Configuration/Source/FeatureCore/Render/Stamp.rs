//! # FeatureCore::Render::Stamp: one public FeatureCore projection renderer leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `FeatureCore::Render::Stamp` definition and body verbatim; sibling calls resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `FeatureCore::Render` router; behavior and rendered bytes are unchanged.

/// Fill the canonical `Land.Certificate/1` provenance fields from the core.
pub fn Fn(
	Input: &super::Derive::Input,

	Core: &Core,

	Certificate: &mut Hosted::Derivation::Certificate,
) {
	use Hosted::Certificate::{DigestRow, Invariant};

	Hosted::Provenance::Emit::Attach(
		&Hosted::Provenance::Emit::Generator::New(
			"Maintain FeatureCore",
			Contract::Version,
			Contract::DomainID,
			"cargo run -q -p Maintain -- FeatureCore",
		),
		Certificate,
	);

	let Missing = |Path: &str| {
		DigestRow {
			Path: Path.to_string(),

			Kind: String::from("Missing"),

			SHA256: String::new(),

			Bytes: 0,

			Policy: String::new(),
		}
	};

	let mut Inputs: Vec<DigestRow> = Vec::new();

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

	let mut Outputs: Vec<DigestRow> = Vec::new();

	Outputs.push(
		DigestRow::From_Text(Contract::RuntimeModule, &Render_Rust(Core))
			.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(Contract::DefinesModule, &Render_TS(Core))
			.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::CapabilityTypeScriptModule,
			&Render_Capability_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::RuntimeTypeScriptModule,
			&Render_Runtime_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::ServicePlanModule,
			&super::ServicePlan::Render_Rust(Core),
		)
		.With_Policy("CheckedIn"),
	);

	Outputs.push(
		DigestRow::From_Text(
			Contract::ServicePlanTypeScriptModule,
			&super::ServicePlan::Render_TS(Core),
		)
		.With_Policy("CheckedIn"),
	);

	match super::ProfileSurfaces::Matrix_Of(Core, &Input.Root) {
		Ok(Matrix) => {
			Outputs.push(
				DigestRow::From_Text(
					Contract::ProfileSurfacesModule,
					&super::ProfileSurfaces::Render_Rust(&Matrix),
				)
				.With_Policy("CheckedIn"),
			);

			Outputs.push(
				DigestRow::From_Text(
					Contract::ProfileSurfacesTypeScriptModule,
					&super::ProfileSurfaces::Render_TS(&Matrix),
				)
				.With_Policy("CheckedIn"),
			);
		},

		Err(_) => {
			Outputs.push(Missing(Contract::ProfileSurfacesModule));

			Outputs.push(Missing(Contract::ProfileSurfacesTypeScriptModule));
		},
	}

	Certificate.Outputs = Outputs;

	Certificate.Invariants = Core
		.Invariants
		.iter()
		.map(|Each| {
			Invariant {
				ID: Each.ID.clone(),

				Ok: Each.Ok,

				Detail: Each.Detail.clone(),
			}
		})
		.collect();

	let mut Findings: Vec<Hosted::Derivation::Finding> = Vec::new();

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

	let mut Metadata = BBTreeMap::new();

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

	Hosted::Certificate::Canonicalize(Certificate);
}


use super::Render_Rust::Fn as Render_Rust;
use super::Render_Capability_TS::Fn as Render_Capability_TS;
use super::Render_Runtime_TS::Fn as Render_Runtime_TS;
use super::Render_TS::Fn as Render_TS;

use std::fmt::Write as _;
use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::FeatureCore::Model::{
	Core,
	FeatureDef,
	FeatureRow,
	FeatureSnapshot,
	Policy,
};

use super::super::{Contract, Resolve};
