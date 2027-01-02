//! # CodegenIdentity::Identity::Vocabulary: folded identifier enums and redb vocabulary rows
//!
//! ## Contract
//!
//! - `Emit(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the typed Rest
//!   facts in `Target/Knowledge.redb` (`commands`, `menus`, `keybindings` and
//!   `Upstream::Contribution*` rows), resolve the canonical language-id set
//!   through `Maintain.LanguageAssociations`
//!   (`::LanguageAssociations::Facts::Language_IDs`, which owns the
//!   supplemental manifest boundary), render the folded Rust module (the
//!   `LanguageID` enum plus the typed `Vocabulary` enum and re-exported
//!   `Entry`/`View` read model), write it under Common's generated Rust tree
//!   through `Generator::Codegen::Engine::Emit::Write` (write-if-changed),
//!   write the compact Rust `ContextKey` typed accessor module over the
//!   published `ContextKey` vocabulary rows and the shared TypeScript
//!   `ContextKey` catalog module (the 1,281 generated keys for the TypeScript
//!   boundary), plus the two recorded Sky canonical semantic-token legend
//!   modules through the same write-if-changed stage, and publish the remaining
//!   nine vocabularies (including `ContextKey`) as typed
//!   `Derived::Kind::Enum::IdentifierVocabulary` rows in
//!   `Target/Knowledge.redb` through `Publish::Fn`. Returns whether any output
//!   changed.
//! - `MUST` derive every identifier from the typed Rest store rows (and the
//!   authored supplemental language manifest) with no hand-maintained list
//!   (mechanism: `Facts::Fn` reads only the shared store and that manifest).
//! - `MUST` keep compile-time enums only where they truly fold: `LanguageID`
//!   variants are consumed as constants (`Mountain`'s syntax-highlighting
//!   target table). Every other vocabulary is runtime data and lives in the
//!   typed redb rows, read through
//!   `Common::Generated::IdentifierVocabulary::View` (mechanism:
//!   `Render::Folded` / `Render::Stored` / `Render::Rows`).
//! - `MUST` refuse raw identifier literals in migrated consumer files
//!   (mechanism: `Banned::Fn` scans each declared consumer for the exact quoted
//!   vocabulary strings).
//! - `MUST NOT` write in `DryRun`: the Rust write goes through
//!   `Generator::Codegen::Engine::Emit::Write`, which compares without writing
//!   when `DryRun` is true; `Publish::Fn` compares the stored rows and never
//!   writes when `DryRun` is true.
//! - `MUST` emit the `ContextKey` projection in two bounded forms from the one
//!   `ContextKey` vocabulary: the compact Rust typed accessor over the
//!   `Store::Derived::IdentifierVocabulary` rows (`Render::ContextKey_Rust`,
//!   `Constants::ContextKey_Rust`, no key table) and the TypeScript catalog
//!   (`Render::ContextKey_TypeScript`, `Constants::ContextKey_TypeScript`, for
//!   the browser/test boundary that cannot read redb), so Rust and TS derive
//!   from one input vocabulary; `MUST` also emit the two recorded Sky canonical
//!   semantic-token legend modules (`Constants::SemanticTokenTypes_TypeScript` /
//!   `Constants::SemanticTokenModifiers_TypeScript`) from
//!   `Common::LanguageFeature::DTO::SemanticTokenLegend` through
//!   `Generator::Codegen::SemanticTokenLegend`; `MUST NOT` emit TypeScript for
//!   the other identifier vocabularies, which are consumed through the typed
//!   Rust/store surface only.
//! - Each module probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Bytes_Emits`/`Emit::Skip::Begin` with the canonical
//!   identifier-input digest (`Render::Digest(&Categories)`), renderer identity
//!   and producer before rendering; a hit whose existing output still has its
//!   recorded SHA-256 skips rendering and writing, missed modules render
//!   concurrently on the bounded ordered pool, then write through the one write
//!   stage in declaration order and record their pre-render markers on a real
//!   run.
//!
//! ## Limits
//!
//! - Status-bar IDs are the status-bar command IDs present in the store
//!   `commands` table; no separate upstream status-bar-entry fact exists.
//! - Menu groups are the static group tokens from the store `menus` table;
//!   expression groups are not identifiers and are excluded.
//! - Does not scan upstream `extensions/*/package.json`; Rest owns that scan.
//! - Does not register a new generator row: `Maintain Codegen Identity` is the
//!   existing registered owner that calls this module.

pub mod Constants;

pub mod Facts;

pub mod Publish;

pub mod Render;

/// Emit the folded Rust module and publish the store-backed vocabulary rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when an input fact is missing or malformed, when a
/// rendered module is refused by the write stage, when the redb publication is
/// refused, or when a migrated consumer still contains a raw vocabulary
/// literal.
pub fn Emit(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Categories = Facts::Fn(LandRoot).map_err(RuntimeErrorEnum::Manifest)?;

	Banned(LandRoot, &Categories).map_err(RuntimeErrorEnum::Manifest)?;

	let Material = Render::Digest(&Categories);

	let Legend_Material = ::Generator::Codegen::SemanticTokenLegend::Material();

	let Emits = ::CodegenOutput::Output::Batch::Bytes_Emits(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::Rust),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Identity::Vocabulary::RenderRust/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(Render::Rust::Fn(&Categories).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::ContextKey_Rust),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Identity::Vocabulary::ContextKeyRust/2",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(Render::ContextKey_Rust(&Categories).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::ContextKey_TypeScript),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Identity::Vocabulary::ContextKeyTypeScript/1",
				Material,
				Render: Box::new(|| {
					Ok(Render::ContextKey_TypeScript(&Categories).into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::SemanticTokenTypes_TypeScript),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Identity::Vocabulary::SemanticTokenTypesTypeScript/1",
				Material: Legend_Material.clone(),
				Render: Box::new(|| {
					Ok(::Generator::Codegen::SemanticTokenLegend::Types_TypeScript().into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(Constants::SemanticTokenModifiers_TypeScript),
				Producer: Constants::Producer,
				Renderer: "Codegen::Generator::Identity::Vocabulary::SemanticTokenModifiersTypeScript/1",
				Material: Legend_Material,
				Render: Box::new(|| {
					Ok(::Generator::Codegen::SemanticTokenLegend::Modifiers_TypeScript().into_bytes())
				}),
			},
		],
	)?;

	let Store_Changed = Publish::Fn(LandRoot, &Categories, DryRun)
		.map_err(RuntimeErrorEnum::Manifest)?;

	Ok(Show::Fn("identity-vocabulary", &Emits) || Store_Changed)
}

/// Refuse a migrated consumer that still spells a generated identifier raw.
fn Banned(
	LandRoot: &Path,

	Categories: &Facts::Categories,
) -> Result<(), String> {
	let Consumers: [(&str, &[String]); 1] = [(
		"Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/SyntaxHighlighting/Languages.rs",
		&Categories.LanguageID[..],
	)];

	let mut Found: Vec<String> = Vec::new();

	for (Relative, IDs) in Consumers {
		let At = LandRoot.join(Relative);

		let Handle = std::fs::File::open(&At).map_err(|Why| {
			format!("identifier-vocabulary consumer {Relative}: {Why}")
		})?;

		let mut Matched: Vec<String> = Vec::new();

		for Line in std::io::BufReader::new(Handle).lines() {
			let Line = Line.map_err(|Why| {
				format!("identifier-vocabulary consumer {Relative}: {Why}")
			})?;

			for ID in IDs {
				let Literal = format!("\"{ID}\"");

				if Line.contains(Literal.as_str())
					&& !Matched.contains(&Literal)
				{
					Matched.push(Literal);
				}
			}
		}

		for ID in IDs {
			let Literal = format!("\"{ID}\"");

			if Matched.contains(&Literal) {
				Found.push(format!("{Relative}: {Literal}"));
			}
		}
	}

	if Found.is_empty() {
		Ok(())
	} else {
		Err(format!(
			"raw identifier literal(s) remain; consume the generated IdentifierVocabulary constants instead: {}",
			Found.join(", ")
		))
	}
}

use std::{io::BufRead, path::Path};

use ::Generator::{
	Codegen::Engine::{Emit, Show},
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};
