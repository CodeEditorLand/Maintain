//! # Registry::Validators::Inputs: declared inputs for registry-derived validators
//!
//! ## Contract
//!
//! - `Fn(Name)`: declared inputs of one registry-derived validator, built from
//!   the shared `GeneratorRegistry::Input::Derived::Registry_Base()` fragment,
//!   every generator/derivation/extra-artifact input projected by
//!   `GeneratorRegistry::Input::Derived::Gate_Inputs(Name, true)` (rows whose
//!   `Gate` equals the validator name), and only the validator-specific extras
//!   in this file.
//! - `NAMES`: the validators whose name matches `GeneratorRegistry` row `Gate`
//!   values (`facts`, `knowledge-dce`, `service-graph`, `tauri-surface`,
//!   `build-config`, `nls`); `derivations` stays on
//!   `Registry::Derivation::Inputs::Fn()`.
//!
//! ## Limits
//!
//! - Metadata only; derived inputs never scan the filesystem and never replace
//!   validator behavior. Unknown names return an empty slice.

static NAMES: &[&'static str] = &[
	"facts",
	"knowledge-dce",
	"service-graph",
	"tauri-surface",
	"build-config",
	"nls",
];

/// Declared inputs of one registry-derived validator by name.
pub(super) fn Fn(Name: &'static str) -> &'static [Input_Declaration] {
	static CELL: std::sync::OnceLock<
		std::collections::BTreeMap<&'static str, Vec<Input_Declaration>>,
	> = std::sync::OnceLock::new();

	let Map = CELL.get_or_init(|| {
		let mut Map = std::collections::BTreeMap::new();

		for Name in NAMES {
			Map.insert(*Name, Build(Name));
		}

		Map
	});

	Map.get(Name).map(Vec::as_slice).unwrap_or(&[])
}

fn Build(Name: &'static str) -> Vec<Input_Declaration> {
	let mut Out: Vec<Input_Declaration> = Vec::new();

	for Declaration in Derived::Gate_Inputs(Name, true) {
		Push(&mut Out, Declaration);
	}

	for Declaration in Derived::Registry_Base() {
		Push(&mut Out, Declaration);
	}

	match Name {
		"facts" => {
			for Extra in [
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Facts.rs",
				),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Rest/Commands.rs",
				),
				Declare_File("Element/Sky/Source/Generated"),
				Declare_File(
					"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.FactScan"),
				Declare_File("Element/Rest/Configuration/Source/Fact"),
			] {
				Push(&mut Out, Extra);
			}
		},
		"knowledge-dce" => {
			for Extra in [
				Declare_File(
					"Element/Maintain/Configuration/Source/Validate/Check/Knowledge_DCE_Parity.rs",
				),
				Declare_File(
					"Element/Maintain/Generator/Source/KnowledgeDCE",
				),
			] {
				Push(&mut Out, Extra);
			}
		},
		"service-graph" => {
			for Extra in [
				Declare_File("Element/Maintain/ServiceGraph/Source"),
				Declare_File(
					"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts",
				),
				Declare_File(
					"Element/Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
				),
				Declare_Digest("Target/Knowledge.redb#Contract.Schema"),
			] {
				Push(&mut Out, Extra);
			}
		},
		"tauri-surface" => {
			for Extra in [
				Declare_File(
					"Element/Maintain/Configuration/Source/Tools/TauriSurface",
				),
				Declare_File("Element/Mountain/permissions"),
				Declare_File(
					"Element/Mountain/Configuration/Generated/Tauri",
				),
				Declare_Digest("Target/Knowledge.redb#Upstream.TauriConfig"),
			] {
				Push(&mut Out, Extra);
			}
		},
		"build-config" => {
			for Extra in [
				Declare_File(
					"Element/Maintain/ToolsCore/Source/BuildConfig.rs",
				),
				Declare_File("Element/Mountain/Cargo.toml"),
			] {
				Push(&mut Out, Extra);
			}
		},
		"nls" => {
			for Extra in [
				Declare_File("Element/Maintain/ToolsCore/Source/NLS"),
				Declare_File(
					"Element/Common/Configuration/Source/Generated/NLS",
				),
				Declare_File("Element/Sky/Source/Generated/NLS"),
			] {
				Push(&mut Out, Extra);
			}
		},
		_ => {},
	}

	Out
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Derived::{self, Push};
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
