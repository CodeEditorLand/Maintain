//! # Validate::Check::Environment_Registry: environment registry rows are unique and raw env reads stay ratcheted
//!
//! ## Contract
//!
//! - `registry-rows`: row names and generated accessor symbols must be unique;
//!   an `Enum` row with a non-empty default must list that default in
//!   `Allowed`. One `Pass` row or one `Error` per violation.
//! - `no-raw-environment-reads`: maps the report of the one raw-read ratchet
//!   owner `Gate::Check::Surface::Build_Environment_Read_Check::Raw_Read_Scan`
//!   into `ValidateModel::Report` rows: every new raw environment read beyond the
//!   per-area `BASELINE` is an `Error`, an area below its recorded baseline is
//!   an `environment-raw-stale` `Info` row, and remaining reads in ratcheted
//!   areas are an `environment-raw-baseline` `Info` row. The scan,
//!   `OWNER_FILES`, marker-table `NON_READ_FILES`, token lists, ignore
//!   directories and the `BASELINE` table live in
//!   `Build_Environment_Read_Check`; this validator owns no second scan or
//!   baseline. Do not add rows to hide new raw reads.
//! - Generated accessor freshness
//!   (`Substrate/Hosted/Source/Environment/Typed.rs` and
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts` plus the
//!   compact `Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.
//!   ts` read/write helpers and per-owner `EnvironmentRegistry/<Owner>.ts`
//!   modules re-exported by it) is owned by the
//!   `Maintain.Codegen.EnvironmentRegistry` generator and checked by
//!   `Gate::Check::Surface::Codegen_Check`; this validator no longer repeats
//!   it.
//! - `MUST` report every new hit, not stop at the first.
//! - `MUST` be registered in `Validate::Registry::All` (name
//!   `environment-registry`), which makes it run in `Maintain Validate` and in
//!   `Maintain Gate` through `Gate::Derivation::ValidationHarnessCheck`.
//!
//! ## Limits
//!
//! - The raw-read scan is line-oriented (`Hosted::Boundary::Scan`), not an AST;
//!   its limits are documented with the owner in
//!   `Build_Environment_Read_Check`.
//! - This validator does not inspect generated accessor bytes; `CodegenCheck`
//!   compares them byte-for-byte against the generator's dry run.

/// Report the environment registry row invariants and the delegated raw-read
/// ratchet rows.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("environment-registry");

	let mut Names = BBTreeSet::new();

	let mut Symbols = BBTreeSet::new();

	let mut Registry_Errors:Vec<String> = Vec::new();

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

	let Raw =
		crate::Gate::Check::Surface::Build_Environment_Read_Check::Raw_Read_Scan(&Root);

	if Raw.New_Hits.is_empty() {
		Out.Pass(
			"no-raw-environment-reads",
			&format!(
				"{} source files scanned; 0 new raw environment reads",
				Raw.Scanned
			),
		);
	} else {
		for Each in &Raw.New_Hits {
			Out.Error("no-raw-environment-reads", Each);
		}
	}

	for (Area, Actual, Expected) in &Raw.Below {
		Out.Info(
			"environment-raw-stale",

			&format!(
				"{Area}: {Actual} raw environment read(s) remain, below the recorded baseline {Expected}; lower the baseline to {Actual}"
			),
		);
	}

	if Raw.Total > 0 {
		Out.Info(
			"environment-raw-baseline",

			&format!(
				"{} raw environment read(s) remain in {} ratcheted area(s); migrate them to Hosted::Environment::Read or the generated accessors and lower the baseline",

				Raw.Total, Raw.Active
			),
		);
	}

	Out
}

/// Mountain consumers of build/profile keys and the generated table contract.
#[cfg(test)]
mod Test {
	use std::path::{Path, PathBuf};

	use bbtree::unsync::BBTreeSet;

	fn Root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }

	fn Mountain_Source(Relative:&str) -> String {
		let At =
			Root().join("Element/Mountain/Configuration/Source").join(Relative);

		std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()))
	}

	/// Mountain product identity and tier capabilities resolve through their
	/// single owners (`ProductRouter::Identity`, `Generated_FeatureCore::Runtime`)
	/// and build-only inputs through the baked snapshot (`LandFixTier::Baked.Resolve`,
	/// owned by `Hosted::Environment::Baked::Snapshot`), never a raw process env
	/// read that ignores the resolved profile/overlay env.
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
}

use bbtree::unsync::BBTreeSet;

use ::ValidateModel::{Options, Report};
