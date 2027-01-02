//! # Registry::Derivation::Inputs: declared inputs of the derivations validator
//!
//! ## Contract
//!
//! - `Fn()`: the fixed catalog/ledger files plus every generator and derivation
//!   source directory derived from `GeneratorRegistry::Generator::Generators::Fn()`,
//!   `Derivation_Source_Directories()` and `Other_Artifacts()`.
//!
//! ## Limits
//!
//! - Read-only declaration; it never scans the filesystem.

/// Declared inputs of the `derivations` validator: the fixed catalog/ledger
/// files plus every generator and derivation source directory derived from
/// `GeneratorRegistry::Generator::Generators::Fn()` / `Derivations()` / `Other_Artifacts()`.
pub(crate) fn Fn() -> &'static [Input_Declaration] {
	static CELL: std::sync::OnceLock<Vec<Input_Declaration>> =
		std::sync::OnceLock::new();

	CELL.get_or_init(|| {
		let mut Out: Vec<Input_Declaration> = vec![
			Declare_File(
				"Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs",
			),
			Declare_File(
				"Element/Maintain/Configuration/Validate/Derivations.json",
			),
			Declare_File("Element/Maintain/Configuration/Source/Derivation"),
			Declare_File("Element/Maintain/Configuration/Source/Registry.rs"),
			Declare_File(
				"Element/Maintain/GeneratorRegistry/Source",
			),
			Declare_File("Element/Maintain/Configuration/Source/Registry"),
			Declare_File("Element/Maintain/Configuration/Source/Codegen"),
			Declare_File("Element/Maintain/FeatureCore/Source"),
			Declare_File("Element/Maintain/Knowledge/Source"),
			Declare_File("Element/Rest/Generated/Fact"),
			Declare_File(
				"Element/Rest/Configuration/Source/CLI/Run/Inspect/Fact/FactTable/Tree.rs",
			),
			Declare_File("Element/Mountain/Cargo.toml"),
			Declare_File(".config/land/generated/Profile_Descriptors.rs"),
			Declare_File(".config/land/generated/pairings.toml"),
			Declare_Digest("Target/Knowledge.redb#DerivedGenerationRegistry"),
		];

		for Directory in ::GeneratorRegistry::Generator::Generator_Source_Directories::Fn()
			.into_iter()
			.chain(::GeneratorRegistry::Derivation::Derivation_Source_Directories::Fn())
		{
			let Declaration = Declare_File(Directory);

			if !Out.contains(&Declaration) {
				Out.push(Declaration);
			}
		}

		Out
	})
	.as_slice()
}

use ::GeneratorRegistry::Input::Declare_Digest::Fn as Declare_Digest;
use ::GeneratorRegistry::Input::Declare_File::Fn as Declare_File;
use ::GeneratorRegistry::Input::Input_Declaration::Struct as Input_Declaration;
