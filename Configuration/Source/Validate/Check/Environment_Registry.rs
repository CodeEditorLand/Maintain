//! # Validate::Check::Environment_Registry: environment registry rows and vocabulary stay unique
//!
//! ## Contract
//!
//! - `registry-rows`: row names and generated accessor symbols must be unique;
//!   an `Enum` row with a non-empty default must list that default in
//!   `Allowed`. One `Pass` row or one `Error` per violation.
//! - `vocabulary-rows`: the one environment vocabulary
//!   (`Hosted::Environment::Vocabulary`) validates: external inventory rows and
//!   derived overlay keys are unique identifiers with owners/descriptions and
//!   no derived key collides with a registry or external row.
//! - Generated accessor freshness
//!   (`Substrate/Hosted/Source/Environment/Typed.rs` and
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts` plus the
//!   compact `Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.
//!   ts` read/write helpers and per-owner `EnvironmentRegistry/<Owner>.ts`
//!   modules re-exported by it) is owned by the
//!   `Maintain.Codegen.EnvironmentRegistry` generator and checked by
//!   `Gate::Check::Surface::Internal::Codegen_Check`; this validator no longer repeats
//!   it.
//! - `no-hand-baked-key-lists`: the closed baked/identity owners
//!   (`Compositional::Environment::Prewarm::Prewarm_Rows`,
//!   `Element/Mountain/Configuration/Build.rs`, `ProductRouter::Identity`,
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor` and its
//!   `EnvironmentIdentity` module) must derive their baked/identity key sets
//!   from `Hosted::Environment::Registry` `Scope::Baked` rows and
//!   `Common::Generated::ProductIdentity::Identity_Fields`; a hand-listed env
//!   or product key literal, or a missing owner-derivation marker, is an
//!   `Error`. Test modules are excluded from the scan.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All` (name
//!   `environment-registry`), which makes it run in `Maintain Validate` and in
//!   `Maintain Gate` through `Gate::Derivation::ValidationHarnessCheck`.
//!
//! ## Limits
//!
//! - This validator does not inspect generated accessor bytes; `CodegenCheck`
//!   compares them byte-for-byte against the generator's dry run.

/// Report the environment registry row invariants, vocabulary rows and
/// hand-baked key-list findings.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("environment-registry");

	let mut Names = BBTreeSet::new();

	let mut Symbols = BBTreeSet::new();

	let mut Registry_Errors: Vec<String> = Vec::new();

	for Row in Hosted::Environment::Registry::Rows() {
		if !Names.insert(Row.Name) {
			Registry_Errors
				.push(format!("duplicate environment row `{}`", Row.Name));
		}

		if !Symbols.insert(Row.Symbol) {
			Registry_Errors.push(format!(
				"duplicate generated accessor symbol `{}`",
				Row.Symbol
			));
		}

		if Row.Kind == Hosted::Environment::Registry::Kind::Enum
			&& !Row.Default.is_empty()
			&& !Row.Allowed.contains(&Row.Default)
		{
			Registry_Errors.push(format!(
				"row `{}` default `{}` is not one of its allowed values",
				Row.Name, Row.Default
			));
		}
	}

	if Registry_Errors.is_empty() {
		Out.Pass(
			"registry-rows",
			&format!(
				"{} environment-variable rows with unique names and symbols",
				Hosted::Environment::Registry::Rows().len()
			),
		);
	} else {
		for Each in &Registry_Errors {
			Out.Error("registry-rows", Each);
		}
	}

	match Hosted::Environment::Vocabulary::Validate() {
		Ok(()) => {
			Out.Pass(
				"vocabulary-rows",

				&format!(
					"{} external inventory rows and {} derived overlay keys classified against {} registry rows",

					Hosted::Environment::Vocabulary::External_Rows().len(),

					Hosted::Environment::Vocabulary::Derived_Rows().len(),

					Hosted::Environment::Registry::Rows().len()
				),
			);
		},

		Err(Each) => {
			Out.Error("vocabulary-rows", &Each);
		},
	}

	let Hand_List = Hand_List_Findings(&Root);

	if Hand_List.is_empty() {
		Out.Pass(
			"no-hand-baked-key-lists",

			"baked/identity owners derive their key sets from Hosted::Environment::Registry Scope::Baked and Common::Generated::ProductIdentity::Identity_Fields",
		);
	} else {
		for Each in &Hand_List {
			Out.Error("no-hand-baked-key-lists", Each);
		}
	}

	Out
}

/// One source-shape rule for the hand-list rejection: required
/// owner-derivation markers and banned hand-listed key literals (test modules
/// excluded).
struct Hand_List_Rule {
	Path: &'static str,

	Required: &'static [&'static str],

	Banned: &'static [&'static str],
}

/// Closed baked/identity owners and the markers that prove they derive their
/// key sets from the single owners.
const HAND_LIST_RULES: &[Hand_List_Rule] = &[
	Hand_List_Rule {
		Path: "Substrate/Compositional/Source/Environment/Prewarm/Prewarm_Rows.rs",

		Required: &["Hosted::Environment::Registry::Find", "Scope::Baked"],

		Banned: &[
			"starts_with(\"Tier\")",
			"starts_with(\"Product\")",
			"starts_with(\"Network\")",
			"RESOLVED_PROFILE_KEYS",
			"\"TierIPC\"",
			"\"TierWebSocket\"",
			"\"ProductVersion\"",
			"\"ProductFlavor\"",
		],
	},
	Hand_List_Rule {
		Path: "Element/Mountain/Configuration/Build.rs",

		Required: &["Hosted::Environment::Registry::Rows()", "Scope::Baked"],

		Banned: &[
			"RESOLVED_PROFILE_KEYS",
			"\"TierIPC\"",
			"\"TierWebSocket\"",
			"\"ProductFlavor\"",
			"\"TierCommandEventBroadcast\"",
			"\"MistDNS\"",
		],
	},
	Hand_List_Rule {
		Path: "Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Product/ProductRouter/Identity.rs",

		Required: &[
			"Common::Generated::ProductIdentity::Identity_Fields",
			"Hosted::Environment::Read::String",
		],

		Banned: &[
			"\"ProductApplicationName\"",
			"\"ProductCommit\"",
			"\"ProductVersion\"",
			"\"ProductURLProtocol\"",
			"\"ProductNameShort\"",
			"IdentityField {",
		],
	},
	Hand_List_Rule {
		Path: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor/EnvironmentIdentity.rs",

		Required: &[
			"Common::Generated::ProductIdentity::Identity_Fields",
			"Hosted::Environment::Registry::Rows",
			"Scope::Baked",
		],

		Banned: &[
			"\"ProductVersion\"",
			"\"ProductCommit\"",
			"\"MistDNS\"",
			"\"TierCommandEventBroadcast\"",
		],
	},
	Hand_List_Rule {
		Path: "Element/Maintain/DeriveTransport/Source/Transport/Project/SurfaceDescriptor/Derive.rs",

		Required: &["EnvironmentIdentity::Rows"],

		Banned: &[
			"\"ProductVersion\"",
			"\"MistDNS\"",
			"\"TierCommandEventBroadcast\"",
		],
	},
];

/// Hand-list findings for one rule's non-test source text.
fn Hand_List_Text(Rule: &Hand_List_Rule, Text: &str) -> Vec<String> {
	let Code = Text.split("\n#[cfg(test)]").next().unwrap_or(Text);

	let mut Findings: Vec<String> = Vec::new();

	for Required in Rule.Required {
		if !Code.contains(Required) {
			Findings.push(format!(
				"{}: must derive its key set from the single owner (missing `{Required}`)",
				Rule.Path
			));
		}
	}

	for Banned in Rule.Banned {
		if Code.contains(Banned) {
			Findings.push(format!(
				"{}: hand-listed key marker `{Banned}`; derive the key set from Hosted::Environment::Registry Scope::Baked / Common::Generated::ProductIdentity::Identity_Fields instead",

				Rule.Path
			));
		}
	}

	Findings
}

/// Check the closed baked/identity owners for hand-listed key tables. Scratch
/// fixture roots without the Land tree skip the scan; the real tree is strict.
pub fn Hand_List_Findings(Root: &std::path::Path) -> Vec<String> {
	if !Root.join("Element/Maintain/DeriveTransport/Cargo.toml").exists() {
		return Vec::new();
	}

	let mut Findings: Vec<String> = Vec::new();

	for Rule in HAND_LIST_RULES {
		let At = Root.join(Rule.Path);

		match std::fs::read_to_string(&At) {
			Ok(Text) => Findings.extend(Hand_List_Text(Rule, &Text)),

			Err(Cause) => {
				Findings.push(format!(
					"{}: unreadable hand-list owner: {Cause}",
					Rule.Path
				))
			},
		}
	}

	Findings
}

/// Mountain consumers of build/profile keys and the generated table contract.
#[cfg(test)]
mod Test {
	use std::path::{Path, PathBuf};

	use bbtree::unsync::BBTreeSet;

	fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

	fn Mountain_Source(Relative: &str) -> String {
		let At =
			Root().join("Element/Mountain/Configuration/Source").join(Relative);

		std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()))
	}

	/// Mountain product identity and tier capabilities resolve through their
	/// single owners (`ProductRouter::Identity`,
	/// `Generated_FeatureCore::Runtime`) and build-only inputs through the
	/// baked snapshot (`LandFixTier::Baked.Resolve`,
	/// owned by `Hosted::Environment::Baked::Snapshot`), never a raw process
	/// env read that ignores the resolved profile/overlay env.
	#[test]
	fn mountain_consumers_resolve_the_generated_environment() {
		for (Relative, Raw) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Identity.rs",
				concat!("std::env::var", "(\"ProductVersion\")"),
			),
			(
				"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",
				concat!("env::var", "(\"ProductFlavor\")"),
			),
			(
				"Binary/Main/Entry/Setup.rs",
				concat!("env::var", "(\"TierWebSocket\")"),
			),
			(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
				concat!("env::var", "(\"TierWebSocket\")"),
			),
			(
				"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",
				concat!("env::var", "(\"TierCommandEventBroadcast\")"),
			),
			(
				"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
				concat!("env::var", "(\"TierIPC\")"),
			),
		] {
			let Text = Mountain_Source(Relative);

			assert!(
				!Text.contains(Raw),
				"{Relative} still reads the raw process env: {Raw}"
			);
		}

		for (Relative, Expected) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Identity.rs",
				"Generated_FeatureCore::Runtime::Flavor::Current()",
			),
			(
				"ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",
				"ProductRouter::Identity::Frozen(",
			),
			(
				"ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs",
				"ProductRouter::Identity::Resolve(",
			),
			(
				"Binary/Main/Entry/Setup.rs",
				"Generated_FeatureCore::Runtime::Capability::Resolve(\"WebSocket\")",
			),
			(
				"Binary/Main/Entry/Setup.rs",
				"LandFixTier::Baked.Resolve(\"MistDNS\")",
			),
			(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
				"Generated_FeatureCore::Runtime::Capability::Resolve(\"WebSocket\")",
			),
			(
				"Track/Effect/CreateEffectForRequest/Commands/CreateEffect.rs",
				"LandFixTier::Baked.Resolve(\"TierCommandEventBroadcast\")",
			),
			(
				"IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
				"Generated_FeatureCore::Runtime::Capability::Resolve(\"IPC\")",
			),
			(
				"FeatureAvailability/Select.rs",
				"Generated_FeatureCore::Runtime::Flavor::Current()",
			),
		] {
			let Text = Mountain_Source(Relative);

			assert!(
				Text.contains(Expected),
				"{Relative} must resolve through {Expected}"
			);
		}
	}

	/// Cocoon WebSocket configuration only activates when `MistWebSocket` is
	/// compiled.
	#[test]
	fn cocoon_websocket_config_requires_mist_websocket_feature() {
		assert!(
			Mountain_Source(
				"ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs",
			)
			.contains("cfg!(feature = \"MistWebSocket\")"),
			"Cocoon WebSocket config must only activate when MistWebSocket is compiled"
		);
	}

	/// The Mountain build script watches the registry `Scope::Baked` rows it
	/// bakes, deriving the key list from the one environment registry.
	#[test]
	fn build_script_watches_the_baked_registry_keys() {
		let At = Root().join("Element/Mountain/Configuration/Build.rs");

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()));

		assert!(
			Text.contains("Hosted::Environment::Registry::Rows()"),
			"Build.rs must derive the watched baked keys from Hosted::Environment::Registry::Rows()"
		);

		assert!(
			Text.contains("Hosted::Environment::Registry::Scope::Baked"),
			"Build.rs must watch only Scope::Baked rows"
		);

		assert!(
			Text.contains("cargo:rerun-if-env-changed={}"),
			"Build.rs must emit rerun-if-env-changed for the baked registry keys"
		);
	}

	/// The hand-list scan flags hand-listed env/product key literals and a
	/// missing owner-derivation marker, and accepts text derived from the
	/// single owners (negative control for the baked-key-list rejection).
	#[test]
	fn hand_list_scan_flags_hand_listed_keys_and_accepts_owner_derivation() {
		let Rule = &super::HAND_LIST_RULES[0];

		let Hand =
			"pub fn Fn() { for Key in [\"TierIPC\", \"ProductVersion\"] {} }";

		let Findings = super::Hand_List_Text(Rule, Hand);

		assert!(
			Findings.iter().any(|Each| Each.contains("hand-listed key marker")),
			"{Findings:?}"
		);

		let Derived = "Hosted::Environment::Registry::Find(Key).is_some_and(|Row| Row.Scope == Hosted::Environment::Registry::Scope::Baked)";

		assert!(super::Hand_List_Text(Rule, Derived).is_empty());

		let Missing = "pub fn Fn() {}";

		assert!(
			super::Hand_List_Text(Rule, Missing)
				.iter()
				.any(|Each| Each.contains("missing `")),
			"{Missing}"
		);
	}

	/// The live tree derives every baked/identity key set from the single
	/// owners: no hand-listed env/product key literals and no missing
	/// owner-derivation marker.
	#[test]
	fn the_tree_has_no_hand_baked_key_lists() {
		let Findings = super::Hand_List_Findings(&Root());

		assert!(
			Findings.is_empty(),
			"hand-list findings:\n{}",
			Findings.join("\n")
		);
	}
}

use bbtree::unsync::BBTreeSet;
use ::ValidateModel::{Options, Report};
