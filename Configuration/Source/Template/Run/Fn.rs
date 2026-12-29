//! # Template::Run::Fn: feed every Element's template, project the index, save it

/// Feed, project and save the Element index; answer whether it changed.
///
/// # Errors
///
/// Returns `Enum::Refused` when a template render, the index layout or
/// `Runtime::Project::Fn` fails, and `Enum::IO` when the existing index cannot
/// be read for a reason other than absence.
pub fn Fn(LandRoot:&Path, DryRun:bool, Out:Option<&Path>) -> Type<bool> {
	let Target = match Out {
		Some(Each) => Each.to_path_buf(),

		None => LandRoot.join(super::IndexFile::Const),
	};

	let mut Cards:Vec<(String, String)> = Vec::new();

	for Name in Registry::Names {
		let Model = Model::Struct {
			Element:(*Name).to_string(),

			Emoji:Registry::Emoji(Name).unwrap_or("").to_string(),

			Name:(*Name).to_string(),

			URL:format!("{}/{Name}", super::Repository::Const),
		};

		Cards.push((
			(*Name).to_string(),
			Registry::Render(Name, &Model).map_err(Enum::Refused)?,
		));
	}

	let Text = Eliminate::Stage::Emit::Form::Fn(
		&Target,
		&Index::Fn::Fn(&Cards).map_err(Enum::Refused)?,
		"Maintain Template",
	)
	.map_err(|Each| Enum::Refused(Each.to_string()))?;

	let Changed = match match std::fs::read_to_string(&Target) {
		Ok(Each) => Some(Each),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => None,

		Err(Cause) => return Err(Enum::IO(Cause)),
	} {
		Some(Each) => Each != Text,

		None => true,
	};

	Report::Line::Fn(
		Word::Note,
		&["template", &format!("{} element template(s)", Cards.len())],
	);

	let Path_Text = Target.display().to_string();

	match (DryRun, Changed) {
		(true, true) => {
			Report::Detail::Fn(Word::Write, &[&Path_Text, "would write"]);
		},

		(true, false) => {
			Report::Detail::Fn(Word::Skipped, &[&Path_Text]);
		},

		(false, true) => {
			Hosted::File::WriteChanged::Fn(&Target, &Text)
				.map_err(|Each| Enum::IO(std::io::Error::other(Each)))?;

			Report::Detail::Fn(Word::Write, &[&Path_Text]);
		},

		(false, false) => {
			Report::Detail::Fn(Word::Skipped, &[&Path_Text]);
		},
	}

	Ok(Changed
		|| (match Out.is_some() {
			true => false,

			false => {
				let Each = crate::Template::NPMrc::Write::Fn(LandRoot, DryRun)
					.map_err(Enum::Refused)?;

				Report::Detail::Fn(
					Word::Note,
					&["npmrc", if Each { "projected" } else { "unchanged" }],
				);

				Each
			},
		})
		|| (match Out.is_some() {
			true => false,

			false => {
				let Each =
					crate::Template::Profiles::Project::Fn(LandRoot, DryRun)
						.map_err(Enum::Refused)?;

				Report::Detail::Fn(
					Word::Note,
					&["profiles", if Each { "projected" } else { "unchanged" }],
				);

				Each
			},
		})
		|| (match Out.is_some() {
			true => false,

			false => {
				let Each = crate::Template::CargoConfig::Project::Write::Fn(
					LandRoot, DryRun,
				)
				.map_err(Enum::Refused)?;

				Report::Detail::Fn(
					Word::Note,
					&[
						"cargo-config",
						if Each { "projected" } else { "unchanged" },
					],
				);

				Each
			},
		})
		|| (match Out.is_some() {
			true => false,

			false => {
				let Each =
					crate::Template::TsconfigCheck::Write::Fn(LandRoot, DryRun)
						.map_err(Enum::Refused)?;

				Report::Detail::Fn(
					Word::Note,
					&[
						"tsconfig-check",
						if Each { "projected" } else { "unchanged" },
					],
				);

				Each
			},
		}))
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Template::{Index, Model, Registry},
};
use ::Runtime::Report;
