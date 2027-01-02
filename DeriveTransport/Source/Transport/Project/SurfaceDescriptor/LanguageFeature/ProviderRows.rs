//! # DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature::ProviderRows: derive the LanguageFeatures provider kind and ExtHost protocol descriptor rows
//!
//! ## Contract
//!
//! - `Fn(Store_Path, LandRoot) ->
//!   Result<Vec<Common::Surface::Descriptor::Struct>, String>`: derives the
//!   LanguageFeatures provider kinds and ExtHost protocol rows from upstream
//!   `VSCodeProtocol`, `VSCodeSchema` and `VSCodeDTSSurface` facts plus the
//!   typed `ProviderType` owner source; no provider list, method list or API
//!   key is authored here (mechanism: owner reads and word matching).
//! - Refuses unreadable facts or a `ProviderType` source without exactly one
//!   explicit-discriminant enum.
//!
//! ## Limits
//!
//! - One leaf of
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::LanguageFeature`;
//!   the parent module owns the shared contract.

/// Build one descriptor row with the shared defaults.
/// Derive the LanguageFeatures provider kind and ExtHost protocol rows from
/// upstream VS Code facts: protocol shapes (`ExtHostLanguageFeaturesShape`,
/// `MainThreadLanguageFeaturesShape`, `ExtHost*` proxies), schema `languages`
/// register methods, `vscode.d.ts` surface pairs and the Common `ProviderType`
/// enum variants. No provider list, method list or API key is authored here.
pub(in crate::Transport::Project::SurfaceDescriptor) fn Fn(
	Store_Path: &Path,

	LandRoot: &Path,
) -> Result<Vec<Common::Surface::Descriptor::Struct>, String> {
	let Protocol =
		Store::Upstream::VSCodeProtocol::Read(Store_Path).map_err(|Why| {
			format!(
				"surface-descriptor: language-feature protocol facts: {Why}"
			)
		})?;

	let Schema =
		Store::Upstream::VSCodeSchema::Read(Store_Path).map_err(|Why| {
			format!("surface-descriptor: language-feature schema facts: {Why}")
		})?;

	let Dts =
		Store::Upstream::VSCodeDTSSurface::Read(Store_Path).map_err(|Why| {
			format!("surface-descriptor: language-feature d.ts facts: {Why}")
		})?;

	let Provider_Source = std::fs::read_to_string(LandRoot.join(
		"Element/Common/Configuration/Source/Workbench/LanguageFeature/Contract/DTO/ProviderType.rs",
	))
	.map_err(|Why| format!("surface-descriptor: ProviderType source: {Why}"))?;

	let Variants = ProviderTypeVariants::Fn(&Provider_Source)?;

	let Tier = ::FeatureCore::Registry::Capability::Find::Fn("LanguageFeatures")
		.map(|Each| Each.Default.to_string())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| String::from("Mountain"));

	let Provide_Methods: Vec<String> = Protocol
		.Shape_Methods("ExtHostLanguageFeaturesShape")
		.into_iter()
		.map(|Each| Each.Method.clone())
		.filter(|Name| {
			Name.starts_with("$provide") || Name.starts_with("$prepare")
		})
		.collect();

	let Register_Methods: Vec<String> = Protocol
		.Shape_Methods("MainThreadLanguageFeaturesShape")
		.into_iter()
		.map(|Each| Each.Method.clone())
		.filter(|Name| Name.starts_with("$register"))
		.collect();

	let Language_APIs: Vec<String> = Schema
		.Methods
		.iter()
		.filter(|Each| {
			Each.Owner == "languages"
				&& Each.Name.starts_with("register")
				&& Each.Name.ends_with("Provider")
		})
		.map(|Each| Each.Name.clone())
		.collect();

	let Language_Dts: Vec<String> = Dts
		.iter()
		.filter(|Each| {
			Each.Namespace == "languages"
				&& Each.Name.starts_with("register")
				&& Each.Name.ends_with("Provider")
		})
		.map(|Each| Each.Name.clone())
		.collect();

	let Provide_For = AssignMethods::Fn(
		&Provide_Methods,
		&Variants,
		&["provide", "prepare"],
		&[],
	);

	let Register_For = AssignMethods::Fn(
		&Register_Methods,
		&Variants,
		&["register"],
		&["provider", "support"],
	);

	let API_For = AssignMethods::Fn(
		&Language_APIs,
		&Variants,
		&["register"],
		&["provider"],
	);

	let Dts_For = AssignMethods::Fn(
		&Language_Dts,
		&Variants,
		&["register"],
		&["provider"],
	);

	let Provenance = "Maintain.Codegen.Transport@SurfaceDescriptor/1";

	let Tests = "Element/Maintain/Test/Codegen/TransportManifest";

	let mut Out: Vec<Common::Surface::Descriptor::Struct> = Vec::new();

	for Variant in &Variants {
		let Provides = Provide_For.get(Variant).cloned().unwrap_or_default();

		let Registers = Register_For.get(Variant).cloned().unwrap_or_default();

		let APIs = API_For.get(Variant).cloned().unwrap_or_default();

		let Api = APIs
			.first()
			.or_else(|| Dts_For.get(Variant).and_then(|Each| Each.first()));

		let Surface = Api.map(|Name| format!("VSCodeAPI/languages/{Name}"));

		let mut Row = Row::Base::Fn(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeatures",
			Variant,
			Provenance,
		);

		Row.TypeSignature = format!(
			"Provider<{Variant}>(register: [{}]; invoke: [{}])",
			Registers.join(", "),
			Provides.join(", ")
		);

		Row.Direction = "Bidirectional".to_string();

		Row.Request = Provides.first().cloned().unwrap_or_default();

		Row.Response = "ProviderResult".to_string();

		Row.Handle = "ProviderHandle".to_string();

		Row.Key =
			Api.map(|Name| format!("languages.{Name}")).unwrap_or_default();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.Owner = "Mountain".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = "LanguageFeatures".to_string();

		Row.Tier = Tier.clone();

		Row.Family = "LanguageFeaturesProvider".to_string();

		Row.Source =
			"Store::Upstream::VSCodeProtocol+VSCodeSchema+VSCodeDTSSurface"
				.to_string();

		Row.Tests = Tests.to_string();

		let (StateValue, Implementation) =
			match (Provides.is_empty(), Surface.is_some()) {
				(false, true) => {
					(
						State::Lifecycle::Enum::Described,
						State::Implementation::Enum::Native,
					)
				},

				(false, false) => {
					(
						State::Lifecycle::Enum::Described,
						State::Implementation::Enum::Bridge,
					)
				},

				(true, _) => {
					(
						State::Lifecycle::Enum::Declared,
						State::Implementation::Enum::Missing,
					)
				},
			};

		Row.State = StateValue;

		Row.Implementation = Implementation;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1 + Provides.len() as u32 + Registers.len() as u32;

		Out.push(Row);
	}

	for Proxy in &Protocol.ProxyOrder {
		if !Proxy.Name.starts_with("ExtHost")
			|| Proxy.Name == "ExtHostLanguageFeatures"
		{
			continue;
		}

		let Shape = format!("{}Shape", Proxy.Name);

		let Methods: Vec<String> = Protocol
			.Shape_Methods(&Shape)
			.into_iter()
			.map(|Each| Each.Method.clone())
			.collect();

		let mut Row = Row::Base::Fn(
			Kind::Enum::Provider,
			Pattern::Enum::ProviderRegistration,
			"LanguageFeaturesProtocol",
			&Proxy.Name,
			Provenance,
		);

		Row.TypeSignature =
			format!("Protocol<{}>(methods: [{}])", Shape, Methods.join(", "));

		Row.Direction = "Bidirectional".to_string();

		Row.Request = Shape;

		Row.Response = "ExtHostReply".to_string();

		Row.Codec = "Hosted::Boundary".to_string();

		Row.Owner = "Mountain".to_string();

		Row.ReplyPolicy = "Reply".to_string();

		Row.EffectPolicy = "None".to_string();

		Row.Guard = "OwnerGate".to_string();

		Row.SessionScope = "Session".to_string();

		Row.Capability = "LanguageFeatures".to_string();

		Row.Tier = Tier.clone();

		Row.Family = "LanguageFeaturesProtocol".to_string();

		Row.Source = "Store::Upstream::VSCodeProtocol".to_string();

		Row.Tests = Tests.to_string();

		Row.State = State::Lifecycle::Enum::Described;

		Row.Implementation = State::Implementation::Enum::Bridge;

		Row.Verification = State::Verification::Enum::Static;

		Row.Weight = 1 + Methods.len() as u32;

		Out.push(Row);
	}

	Ok(Out)
}

use std::path::Path;

use Common::Surface::{Kind, Pattern, State};

use super::{super::Row, AssignMethods, ProviderTypeVariants};
