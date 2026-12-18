//! # Template::Run: feed every Element's template, project the index, save it
//!
//! ## What this is
//!
//! The one pass behind `Maintain Template`: each Element that exports
//! `Element/<X>/Source/Template.rs` (legacy `Element/<X>/Template.rs` while
//! migrating) is fed a model, its card is rendered through Topcoat, the layout
//! composes the cards, and the result is written when the bytes differ.
//!
//! ## Why it exists
//!
//! The three steps - feed, project, save - are one verb so a rerun is the
//! whole cycle: no half-updated index, and `--DryRun`/`--Check` answer from the
//! same render the write would use.
//!
//! ## What it refuses
//!
//! - A silent missing template: an Element with no exported template is not in
//!   `Registry::Names`, so the run never invents a card for it.
//! - A blind write: `Runtime::Project::Write` leaves identical bytes alone and
//!   the record says `skipped`.
//! - A write on `--DryRun`: the flag returns before `Project::Write`.

use std::path::Path;

use ::Evidential::Word;

use crate::{
	Runtime::{
		Error::{Enum, Result::Type},
		Project,
		Report,
	},
	Template::{Index, Model, Registry},
};

/// The index file the Element templates render into, relative to the Land root.
const IndexFile:&str = "Element/README.md";

/// The repository URL prefix every Element link uses.
const Repository:&str = "https://GitHub.Com/CodeEditorLand";

/// Feed, project and save the Element index; answer whether it changed.
pub fn Fn(LandRoot:&Path, DryRun:bool, Out:Option<&Path>) -> Type<bool> {
	let Target = match Out {
		Some(Each) => Each.to_path_buf(),

		None => LandRoot.join(IndexFile),
	};

	let mut Cards:Vec<(String, String)> = Vec::new();

	for Name in Registry::Names {
		let Model = Model::Struct {
			Element:(*Name).to_string(),

			Name:(*Name).to_string(),

			URL:format!("{Repository}/{Name}"),

			Emoji:Registry::Emoji(Name).unwrap_or("").to_string(),
		};

		let Card = Registry::Render(Name, &Model).map_err(Enum::Refused)?;

		Cards.push(((*Name).to_string(), Card));
	}

	let Text = Index::Fn(&Cards).map_err(Enum::Refused)?;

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
			let _ = Project::Write(&Target, &Text).map_err(Enum::Refused)?;

			Report::Detail(Word::Write, &[&Path_Text]);
		},

		(false, false) => {
			Report::Detail(Word::Skipped, &[&Path_Text]);
		},
	}

	Ok(Changed)
}
