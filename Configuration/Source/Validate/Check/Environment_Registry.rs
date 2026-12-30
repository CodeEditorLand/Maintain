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

	/// Mountain product/tier decisions resolve through the baked environment
	/// snapshot (`LandFixTier::Baked.Resolve`, owned by
	/// `Hosted::Environment::Baked::Snapshot`), never a raw process env read that
	/// ignores the resolved profile/overlay env.
	#[test]
	fn mountain_consumers_resolve_the_generated_environment() {
		for (Relative, Raw) in [
			(
				"IPC/WindServiceHandlers/Shared/Product/ProductRouter/Frozen_Identity.rs",
				concat!("std::env::var", "(\"ProductFlavor\")"),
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

			assert!(
				Text.contains("LandFixTier::Baked.Resolve("),
				"{Relative} must resolve through LandFixTier::Baked.Resolve"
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

	/// The Mountain build script watches the resolved profile keys it bakes.
	#[test]
	fn build_script_watches_the_resolved_profile_keys() {
		let At = Root().join("Element/Mountain/Configuration/Build.rs");

		let Text = std::fs::read_to_string(&At)
			.unwrap_or_else(|Cause| panic!("read {}: {Cause}", At.display()));

		for Key in [
			"ProductFlavor",
			"TierIPC",
			"TierWebSocket",
			"TierCommandEventBroadcast",
			"MistDNS",
		] {
			assert!(
				Text.contains(&format!("\"{Key}\"")),
				"Build.rs must watch the resolved profile key {Key}"
			);
		}

		assert!(
			Text.contains("cargo:rerun-if-env-changed={Key}"),
			"Build.rs must emit rerun-if-env-changed for the resolved profile keys"
		);
	}
}

use bbtree::unsync::BBTreeSet;

use ::ValidateModel::{Options, Report};
