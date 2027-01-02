//! # DeriveTransport::Transport::Project::SurfaceDescriptor::EnvironmentIdentity: Product identity and build-only environment input descriptor rows
//!
//! ## Contract
//!
//! - `Rows(Provenance) -> Vec<Common::Surface::Descriptor::Struct>` projects
//!   two descriptor families from their single generated/typed owners:
//!   - `ProductIdentity` (`State` / `StateSnapshot`, shape `ProductIdentity`,
//!     one row per `Common::Generated::ProductIdentity::Identity_Fields` field)
//!     from the `Maintain Codegen Identity` projection, carrying the
//!     product.json key, its `Product*` override key and the generated value;
//!   - `EnvironmentInput` (`BuildDerivation` / `Derivation`, shape
//!     `EnvironmentInput`, one row per `Hosted::Environment::Registry` row
//!     whose scope is `Scope::Baked`) for build-only runtime inputs.
//! - `MUST` derive every row from the owner tables
//!   (`Common::Generated::ProductIdentity::Identity_Fields` and
//!   `Hosted::Environment::Registry::Rows` filtered by `Scope::Baked`), never
//!   from a local key list (mechanism: loops over the owner rows only).
//! - Every row uses `Owner` `Mountain`, guard `OwnerGate`, provenance
//!   `Maintain.Codegen.Identity@ProductIdentity` / the shared transport
//!   provenance, and the `ProductIdentity` / `EnvironmentInput` family.
//!
//! ## Limits
//!
//! - Derivation only; the parent `SurfaceDescriptor::Derive::Fn` appends these rows
//!   before sorting and validation, and `CodegenTransport` emits the typed
//!   projections and `Store::Derived::SurfaceDescriptor` rows.

/// Derive ProductIdentity and build-only EnvironmentInput descriptor rows.
pub fn Rows(Provenance: &str) -> Vec<Common::Surface::Descriptor::Struct> {
	let mut Rows: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	for Field in Common::Generated::ProductIdentity::Identity_Fields {
		let mut Out = Base::Fn(
			Kind::Enum::State,
			Pattern::Enum::StateSnapshot,
			"ProductIdentity",
			Field.Key,
			"Maintain.Codegen.Identity@ProductIdentity",
		);

		Out.TypeSignature = format!(
			"ProductIdentity<{};override={};value={}>",
			Field.Key,
			Field.Override,
			Field.Value.unwrap_or("None")
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Mountain".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierIdentity".to_string();

		Out.Tier = "All".to_string();

		Out.Family = "ProductIdentity".to_string();

		Out.Source =
			"Common::Generated::ProductIdentity::Identity_Fields".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Native;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 2;

		Rows.push(Out);
	}

	for Input in Hosted::Environment::Registry::Rows() {
		if Input.Scope != Hosted::Environment::Registry::Scope::Baked {
			continue;
		}

		let mut Out = Base::Fn(
			Kind::Enum::BuildDerivation,
			Pattern::Enum::Derivation,
			"EnvironmentInput",
			Input.Name,
			Provenance,
		);

		Out.TypeSignature = format!(
			"EnvironmentInput<{};default={}>",
			Input.Name, Input.Default
		);

		Out.Direction = "Local".to_string();

		Out.Codec = "None".to_string();

		Out.Owner = "Mountain".to_string();

		Out.ReplyPolicy = "None".to_string();

		Out.EffectPolicy = "None".to_string();

		Out.Guard = "OwnerGate".to_string();

		Out.SessionScope = "Global".to_string();

		Out.Capability = "TierEnvironment".to_string();

		Out.Tier = "All".to_string();

		Out.Family = "EnvironmentInput".to_string();

		Out.Source = "Hosted::Environment::Registry::Rows".to_string();

		Out.Tests =
			"Element/Maintain/Test/Codegen/TransportManifest".to_string();

		Out.State = State::Lifecycle::Enum::Described;

		Out.Implementation = State::Implementation::Enum::Native;

		Out.Verification = State::Verification::Enum::Static;

		Out.Weight = 1;

		Rows.push(Out);
	}

	Rows
}

use Common::Surface::{Kind, Pattern, State};

use super::Row::Base;
