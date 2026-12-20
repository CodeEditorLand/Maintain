//! # Template::Run: feed every Element's template, project the index, save it
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>, <Out>) -> Type<bool>`: feeds each Element in
//!   `Registry::Names` a `Model::Struct`, renders its card, composes the index
//!   through `Index::Fn`, projects the canonical `.npmrc` through
//!   `NPMrc::Write` and the shared `.cargo/config.toml` block through
//!   `CargoConfig::Write` onto the Land root and every Element repo, writes
//!   each when the bytes differ and returns whether anything changed.
//! - `MUST` build cards only for Elements in `Registry::Names`; an Element with
//!   no exported template never gets an invented card (mechanism: loop over
//!   `Registry::Names`).
//! - Refuses a write when the rendered text equals the existing bytes: the
//!   `(DryRun, Changed)` match skips `Project::Write` and reports `Skipped`
//!   (mechanism: `match`).
//! - Refuses a write under `DryRun`: the flag returns before `Project::Write`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not update a card for an Element without an exported template.
//! - Does not preserve formatting outside the rendered text; the whole target
//!   file is replaced when it changes.
//! - Does not create the Land root; `Project::Write` is given the resolved
//!   target path.

use std::path::Path;

use Evidential::Word;

use crate::{
	Runtime::{
		Error::{Enum, Result::Type},
		Report,
	},
	Template::{Index, Model, Registry},
};

/// The index file the Element templates render into, relative to the Land root.
const IndexFile:&str = "Element/README.md";

/// The repository URL prefix every Element link uses.
const Repository:&str = "https://GitHub.Com/CodeEditorLand";

/// Feed, project and save the Element index; answer whether it changed.
///
/// # Errors
///
/// Returns `Enum::Refused` when a template render, the index layout or
/// `Project::Write` fails, and `Enum::IO` when the existing index cannot be
/// read for a reason other than absence.
pub fn Fn(LandRoot:&Path, DryRun:bool, Out:Option<&Path>) -> Type<bool> {

	let Target = match Out {
		Some(Each) => Each.to_path_buf(),

		None => LandRoot.join(IndexFile),
	};

	let mut Cards:Vec<(String, String)> = Vec::new();

	for Name in Registry::Names {
		let Model = Model::Struct {
			Element:(*Name).to_string(),

			Emoji:Registry::Emoji(Name).unwrap_or("").to_string(),

			Name:(*Name).to_string(),

			URL:format!("{Repository}/{Name}"),
		};

		let Card = Registry::Render(Name, &Model).map_err(Enum::Refused)?;

		Cards.push(((*Name).to_string(), Card));
	}

	let Text = Eliminate::Emit::Form(
		&Target,

		&Index::Fn(&Cards).map_err(Enum::Refused)?,

		"Maintain Template",
	)
	.map_err(|Each| Enum::Refused(Each.to_string()))?;

	let Existing = match std::fs::read_to_string(&Target) {
		Ok(Each) => Some(Each),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

		Err(Cause) => return Err(Enum::IO(Cause)),
	};

	let Changed = match Existing {
		Some(Each) => Each != Text,

		None => true,
	};

	Report::Line(
		Word::Note,

		&["template", &format!("{} element template(s)", Cards.len())],
	);

	let Path_Text = Target.display().to_string();

	match (DryRun, Changed) {
		(true, true) => {
			Report::Detail(Word::Write, &[&Path_Text, "would write"]);
		},

		(true, false) => {
			Report::Detail(Word::Skipped, &[&Path_Text]);
		},

		(false, true) => {
			Hosted::File::Write_Changed(&Target, &Text)
				.map_err(|Each| Enum::IO(std::io::Error::other(Each)))?;

			Report::Detail(Word::Write, &[&Path_Text]);
		},

		(false, false) => {
			Report::Detail(Word::Skipped, &[&Path_Text]);
		},
	}

	let NPMrcChanged = match Out.is_some() {
		true => false,

		false => {
			let Each = crate::Template::NPMrc::Write(LandRoot, DryRun)
				.map_err(Enum::Refused)?;

			Report::Detail(
				Word::Note,

				&["npmrc", if Each { "projected" } else { "unchanged" }],
			);

			Each
		},
	};

	let CargoConfigChanged = match Out.is_some() {
		true => false,

		false => {
			let Each = crate::Template::CargoConfig::Write(LandRoot, DryRun)
				.map_err(Enum::Refused)?;

			Report::Detail(
				Word::Note,

				&["cargo-config", if Each { "projected" } else { "unchanged" }],
			);

			Each
		},
	};

	let TsconfigCheckChanged = match Out.is_some() {
		true => false,

		false => {
			let Each = crate::Template::TsconfigCheck::Write(LandRoot, DryRun)
				.map_err(Enum::Refused)?;

			Report::Detail(
				Word::Note,

				&[
					"tsconfig-check",

					if Each { "projected" } else { "unchanged" },
				],
			);

			Each
		},
	};

	Ok(Changed || NPMrcChanged || CargoConfigChanged || TsconfigCheckChanged)
}
