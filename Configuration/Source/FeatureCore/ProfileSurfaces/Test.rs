//! # FeatureCore::ProfileSurfaces::Test: unit tests for the profile-parameterized surface matrix

fn Row(Capability: &str, Family: &str, Shape: &str) -> SurfaceDescriptorRow {
	SurfaceDescriptorRow {
		ID: format!("{Shape}.{Family}"),

		Kind: Kind::Enum::HostBoundaryIPC,

		Pattern: Pattern::Enum::RequestResponse,

		Shape: Shape.to_string(),

		Member: Family.to_string(),

		TypeSignature: "sample".to_string(),

		Direction: "ClientToHost".to_string(),

		Request: "string".to_string(),

		Response: "string".to_string(),

		Event: "None".to_string(),

		Stream: "None".to_string(),

		Handle: "None".to_string(),

		Key: "string".to_string(),

		Codec: "Hosted::Boundary".to_string(),

		Owner: "Mountain".to_string(),

		ReplyPolicy: "Reply".to_string(),

		EffectPolicy: "None".to_string(),

		Guard: "OwnerGate".to_string(),

		SessionScope: "Session".to_string(),

		Capability: Capability.to_string(),

		Tier: "Mountain".to_string(),

		Provenance: "Test".to_string(),

		Certificate: "Test".to_string(),

		Tests: "FeatureCore::ProfileSurfaces::Test".to_string(),

		Family: Family.to_string(),

		Source: "Test".to_string(),

		State: State::Lifecycle::Enum::Described,

		Implementation: State::Implementation::Enum::Bridge,

		Verification: State::Verification::Enum::Static,

		Weight: 1,

		Tile: String::new(),

		Match: String::new(),

		Provider: "DefaultProvider".to_string(),

		RowState: "Descriptor".to_string(),
	}
}

#[test]
fn Capability_Name_Resolves_Tier_Prefix_And_Family() {
	let Capabilities: &[CapabilityRow] = Registry::Capability::Capabilities::Fn();

	assert_eq!(
		Capability_Name(
			&Row("TierLogger", "Diagnostics", "Host"),
			Capabilities
		),
		Some("Logger")
	);

	assert_eq!(
		Capability_Name(&Row("", "Logger", "Diagnostics"), Capabilities),
		Some("Logger")
	);

	assert_eq!(
		Capability_Name(
			&Row("TierMainThread", "MainThreadProtocol", "MainThread"),
			Capabilities
		),
		None
	);
}

#[test]
fn Validate_Refuses_Findings_And_Accepts_Empty() {
	let Clean = Matrix {
		Profiles: Vec::new(),

		Variants: Vec::new(),

		Rows: 0,

		CapabilityLinked: 0,

		ProfileIndependent: 0,

		SupportScore: 0.0,

		ClosureClosed: 0,

		ClosureDisabled: 0,

		ClosureGaps: 0,

		Invariants: Vec::new(),

		Findings: Vec::new(),
	};

	assert!(Validate(&Clean).is_ok());

	let mut Broken = Clean;

	Broken.Findings.push("no-functionality-loss: lost=1".to_string());

	assert!(Validate(&Broken).is_err());
}

use ::FeatureCore::{Model::CapabilityRow, Registry};
use Common::Surface::{Kind, Pattern, State, SurfaceDescriptorRow};

use super::{Capability_Name, Matrix, Validate};
