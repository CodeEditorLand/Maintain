//! # Template::Run::Fn: feed every Element's template, project the index, save it
//!
//! ## Contract
//!
//! - The index output is cached under `Hosted::Stage::Cache` with a semantic
//!   input digest over the compiled template registry (name, emoji, repository
//!   URL and authored template source digest per Element) plus the generator
//!   version and output selector. A verified hit skips rendering every card and
//!   the index; on an index miss each Element card has its own
//!   `maintain-template`/`card/<Name>` slot whose rendered text is stored as a
//!   verified content-addressed object keyed by the card's model, template
//!   source digest and the Registry/Ownership/WorkspaceTopology/Dependency
//!   metadata digest, so only changed cards render; the index compares, writes
//!   write-if-changed when not `DryRun` and records the verified file digest.
//!   Index and card cache decisions publish into
//!   `Performance::Metrics::Documentation`.
//! - Folded projections (`NPMrc`, `Profiles`, `CargoConfig`, `TsconfigCheck`,
//!   `Format::Exclusion`) always run; each owns its per-output semantic-digest
//!   reuse.

/// Feed, project and save the Element index and every folded projection;
/// answer whether anything changed.
///
/// # Errors
///
/// Returns `Enum::Refused` when a template render, the index layout or
/// `Runtime::Project::Fn` fails, and `Enum::IO` when the existing index cannot
/// be read for a reason other than absence.
pub fn Fn(LandRoot:&Path, DryRun:bool, Out:Option<&Path>) -> ErrorResultType<bool> {

	let Target = match Out {
		Some(Each) => Each.to_path_buf(),

		None => LandRoot.join(super::IndexFile::Const),
	};

	let At = ::TemplateCore::Stage::At(LandRoot, &Target);

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	let Metadata = ::TemplateCore::Stage::Metadata_Digest(LandRoot);

	let Identity = ::TemplateCore::Stage::Identity(
		"index",

		&::TemplateCore::Stage::Input(
			"index",

			&At,

			&Index_Digest(LandRoot, &Metadata),
		),
	);

	let Decision = ::TemplateCore::Stage::Probe(LandRoot, &Manager, &Identity);

	let Hit = matches!(&Decision, Hosted::Stage::Cache::Probe::Hit(_));

	let Index_Cache = Decision.Cache();

	let Index_Why = Decision.Why();

	let Path_Text = Target.display().to_string();

	let mut Changed = false;

	if Hit {
		Report::Line::Fn(
			Word::Note,

			&[
				"template",

				&format!("{} element template(s)", Registry::Names.len()),
			],
		);

		Report::Detail::Fn(Word::Skipped, &[&Path_Text]);
	} else {
		let mut Cards:Vec<(String, String)> = Vec::new();

		for Name in Registry::Names {
			let Emoji = Registry::Emoji(Name).unwrap_or("");

			let Url = format!("{}/{Name}", super::Repository::Const);

			let Model = Model::TemplateCoreModelRow {
				Element:(*Name).to_string(),

				Emoji:Emoji.to_string(),

				Name:(*Name).to_string(),

				URL:Url.clone(),
			};

			let Card_At = format!("Element/README.md#Card/{Name}");

			let Identity = ::TemplateCore::Stage::Identity(
				&format!("card/{Name}"),

				&::TemplateCore::Stage::Input(
					"card",

					&Card_At,

					&Card_Digest(LandRoot, Name, Emoji, &Url, &Metadata),
				),
			);

			let (Cached, Card_Cache, Card_Why) =
				::TemplateCore::Stage::Card_Read(&Manager, &Identity);

			let Text = match Cached {
				Some(Text) => {
					Record_Documentation(
						Documentation_Kind::Template_Card,

						Card_Cache,

						Card_Why,

						false,
					);

					Text
				},

				None => {
					let Text =
						Registry::Render(Name, &Model).map_err(RuntimeErrorEnum::Refused)?;

					if !DryRun {
						::TemplateCore::Stage::Card_Store(
							&Manager,

							LandRoot,

							&Identity,

							&Card_At,

							&Text,
						);
					}

					Record_Documentation(
						Documentation_Kind::Template_Card,

						Card_Cache,

						Card_Why,

						true,
					);

					Text
				},
			};

			Cards.push(((*Name).to_string(), Text));
		}

		let Text = Eliminate::Stage::Emit::Form::Fn(
			&Target,

			&Index::Fn::Fn(&Cards).map_err(RuntimeErrorEnum::Refused)?,

			"Maintain Template",
		)
		.map_err(|Each| RuntimeErrorEnum::Refused(Each.to_string()))?;

		Changed = match Hosted::File::Same::Text(&Target, &Text) {
			Ok(Same) => !Same,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => true,

			Err(Cause) => return Err(RuntimeErrorEnum::IO(Cause)),
		};

		Report::Line::Fn(
			Word::Note,

			&["template", &format!("{} element template(s)", Cards.len())],
		);

		match (DryRun, Changed) {
			(true, true) => {
				Report::Detail::Fn(Word::Write, &[&Path_Text, "would write"]);
			},

			(true, false) => {
				Report::Detail::Fn(Word::Skipped, &[&Path_Text]);
			},

			(false, true) => {
				Hosted::File::WriteChanged::Fn(&Target, &Text)
					.map_err(|Each| RuntimeErrorEnum::IO(std::io::Error::other(Each)))?;

				let _ = Hosted::Scan::Cache::Note_Write(LandRoot, &[Target.clone()]);

				Report::Detail::Fn(Word::Write, &[&Path_Text]);
			},

			(false, false) => {
				Report::Detail::Fn(Word::Skipped, &[&Path_Text]);
			},
		}

		if !DryRun {
			::TemplateCore::Stage::Record_File(
				LandRoot, &Manager, &Identity, &At, &Target,
			);
		}
	}

	if Hit {
		::PerformanceDocumentation::Record_Reused_Cards(
			Registry::Names.len() as u64,
		);
	}

	Record_Documentation(
		Documentation_Kind::Template_Index,

		Index_Cache,

		Index_Why,

		Changed,
	);

	// Evaluate every folded projection even when the index or an earlier
	// projection changed: each write is independent, so one write run must
	// refresh every stale artefact.
	if Out.is_none() {
		let Each = ::TemplateCore::NPMrc::Write::Fn(LandRoot, DryRun)
			.map_err(RuntimeErrorEnum::Refused)?;

		Report::Detail::Fn(
			Word::Note,

			&["npmrc", if Each { "projected" } else { "unchanged" }],
		);

		Changed = Changed || Each;

		let Each = crate::Template::Profiles::Project::Fn(LandRoot, DryRun)
			.map_err(RuntimeErrorEnum::Refused)?;

		Report::Detail::Fn(
			Word::Note,

			&["profiles", if Each { "projected" } else { "unchanged" }],
		);

		Changed = Changed || Each;

		let Each =
			::TemplateCore::CargoConfig::Project::Write::Fn(LandRoot, DryRun)
				.map_err(RuntimeErrorEnum::Refused)?;

		Report::Detail::Fn(
			Word::Note,

			&["cargo-config", if Each { "projected" } else { "unchanged" }],
		);

		Changed = Changed || Each;

		let Each = ::TemplateCore::TsconfigCheck::Write::Fn(LandRoot, DryRun)
			.map_err(RuntimeErrorEnum::Refused)?;

		Report::Detail::Fn(
			Word::Note,

			&["tsconfig-check", if Each { "projected" } else { "unchanged" }],
		);

		Changed = Changed || Each;

		let Each = ::Format::Exclusion::Project::Fn(LandRoot, DryRun)
			.map_err(RuntimeErrorEnum::Refused)?;

		Report::Detail::Fn(
			Word::Note,

			&["exclusions", if Each { "projected" } else { "unchanged" }],
		);

		Changed = Changed || Each;
	}

	Ok(Changed)
}

/// The current semantic input digest of the generated Element index.
pub fn Input_Digest(LandRoot:&Path) -> String {

	let Metadata = ::TemplateCore::Stage::Metadata_Digest(LandRoot);

	Index_Digest(LandRoot, &Metadata)
}

fn Index_Digest(LandRoot:&Path, Metadata:&str) -> String {

	let mut Parts:Vec<String> = vec![
		String::from("land.template-index/1"),

		::TemplateCore::Stage::Generator.to_string(),

		Metadata.to_string(),

		Registry::Names.len().to_string(),
	];

	for Name in Registry::Names {
		let Emoji = Registry::Emoji(Name).unwrap_or("");

		Parts.push((*Name).to_string());

		Parts.push(Emoji.to_string());

		Parts.push(format!("{}/{Name}", super::Repository::Const));

		Parts.push(Source_Digest(LandRoot, Name));
	}

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Stage::Digest_Parts(&Refs)
}

fn Card_Digest(
	LandRoot:&Path,

	Name:&str,

	Emoji:&str,

	Url:&str,

	Metadata:&str,
) -> String {

	Hosted::Stage::Digest_Parts(&[
		"land.template-card/1",

		::TemplateCore::Stage::Generator,

		Metadata,

		Name,

		Emoji,

		Url,

		&Source_Digest(LandRoot, Name),
	])
}

fn Source_Digest(LandRoot:&Path, Name:&str) -> String {

	Hosted::Digest::File::Fn(&Template_File(LandRoot, Name))
		.unwrap_or_else(|_| String::from("unavailable"))
}

fn Template_File(LandRoot:&Path, Name:&str) -> PathBuf {

	let Element_Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

	let Checkout = LandRoot.join("Element");

	let Legacy = Checkout.join(Name).join("Template.rs");

	let Current = Checkout.join(Name).join("Source/Template.rs");

	let Checkout_File = if Legacy.is_file() { Legacy } else { Current };

	if Checkout_File.is_file() {
		return Checkout_File;
	}

	let Legacy = Element_Root.join(Name).join("Template.rs");

	let Current = Element_Root.join(Name).join("Source/Template.rs");

	if Legacy.is_file() { Legacy } else { Current }
}

use std::path::{Path, PathBuf};

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use ::Runtime::Report;

use crate::Template::Registry;

use ::TemplateCore::{Index, Model};

use ::PerformanceDocumentation::{
	Kind as Documentation_Kind, Record as Record_Documentation,
};
