//! # Codegen::SemanticTokenLegend: render Sky's recorded semantic-token legend modules from Common
//!
//! ## Contract
//!
//! - `Types_TypeScript() -> String`: renders Sky's recorded
//!   `CanonicalTokenTypes.ts` from
//!   `Common::LanguageFeature::DTO::SemanticTokenLegend::Const.TokenTypes`
//!   (24 names, exact order).
//! - `Modifiers_TypeScript() -> String`: renders Sky's recorded
//!   `CanonicalTokenModifiers.ts` from the Common
//!   `Const.TokenModifiers` (10 names, exact order).
//! - `Material() -> String`: deterministic SHA-256 over both rendered modules
//!   for the renderer cache identity.
//! - `MUST` keep the rendered bytes byte-identical to the recorded Sky
//!   modules; the parity test reads them from the repository.
//!
//! ## Limits
//!
//! - Rendering only: `CodegenIdentity::Identity::Vocabulary::Emit` owns the two
//!   output paths and the write-if-changed jobs under `Maintain Codegen
//!   Identity`.

const TYPES_HEADER: &str = "/**\n * # Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value/CanonicalTokenTypes.ts: canonical semantic-token types shared with Mountain.\n *\n * @module Bridge/InstallLanguageFeatures/Value/CanonicalTokenTypes\n */\n\n/**\n * Canonical semantic-token types shared with Mountain's\n * `LanguageFeatureProvider::Metadata::CanonicalTokenTypes`.\n */\n";

const MODIFIERS_HEADER: &str = "/**\n * # Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value/CanonicalTokenModifiers.ts: canonical semantic-token modifiers shared with Mountain.\n *\n * @module Bridge/InstallLanguageFeatures/Value/CanonicalTokenModifiers\n */\n\n/**\n * Canonical semantic-token modifiers shared with Mountain's\n * `LanguageFeatureProvider::Metadata::CanonicalTokenModifiers`.\n */\n";

fn Render(Header: &str, Items: &[&str]) -> String {
	let mut Out = String::from(Header);

	Out.push_str("export default [\n");

	for (Index, Item) in Items.iter().enumerate() {
		if Index > 0 {
			Out.push('\n');
		}

		Out.push('\t');
		Out.push('"');
		Out.push_str(Item);
		Out.push_str("\",\n");
	}

	Out.push_str("];\n");

	Out
}

/// Render Sky's recorded canonical semantic-token types TypeScript module.
pub fn Types_TypeScript() -> String {
	Render(
		TYPES_HEADER,
		Common::LanguageFeature::DTO::SemanticTokenLegend::Const.TokenTypes,
	)
}

/// Render Sky's recorded canonical semantic-token modifiers TypeScript module.
pub fn Modifiers_TypeScript() -> String {
	Render(
		MODIFIERS_HEADER,
		Common::LanguageFeature::DTO::SemanticTokenLegend::Const.TokenModifiers,
	)
}

/// Deterministic cache material covering both rendered legend modules.
pub fn Material() -> String {
	Hosted::Digest::Bytes::Fn(
		format!("{}\n{}", Types_TypeScript(), Modifiers_TypeScript()).as_bytes(),
	)
}

#[cfg(test)]
mod Tests {
	use super::{Material, Modifiers_TypeScript, Types_TypeScript};
	use std::{fs, path::Path};

	#[test]
	fn rendered_legend_matches_recorded_sky_modules() {
		let Recorded = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value");

		assert_eq!(
			Types_TypeScript(),
			fs::read_to_string(Recorded.join("CanonicalTokenTypes.ts"))
				.expect("recorded CanonicalTokenTypes.ts"),
		);

		assert_eq!(
			Modifiers_TypeScript(),
			fs::read_to_string(Recorded.join("CanonicalTokenModifiers.ts"))
				.expect("recorded CanonicalTokenModifiers.ts"),
		);
	}

	#[test]
	fn legend_material_is_deterministic_and_covers_both_modules() {
		assert_eq!(Material(), Material());
		assert_eq!(Material().len(), 64);
		assert_ne!(Material(), Hosted::Digest::Bytes::Fn(b""));
	}
}
