//! # Manual::Write: render changed pages and icon sets, then write or check them
//!
//! ## Contract
//!
//! - On the writing run (`!DryRun && !Check`) each output page has a semantic
//!   input digest from `Manual::Pages`; a `Hosted::Stage::Cache` slot per page
//!   keyed by that digest, the generator identity and the stage configuration
//!   skips rendering when the recorded output is still current, and a miss
//!   renders, writes write-if-changed through `Hosted::File::WriteChanged` and
//!   records the verified file digest. Each icon variant is cached the same way
//!   keyed by its authored SVG digest and output directory digest.
//! - On `--DryRun` and `--Check` every page renders and compares without
//!   consulting or writing the cache, and icons are checked without writing.
//! - Stale generated Markdown files are removed on the writing run even when
//!   every current page was a cache hit.
//!
//! ## Limits
//!
//! - The whole-tree cache in `Manual::Run` owns the aggregate hit; this module
//!   owns per-page and per-icon reuse on a whole-tree miss.
//! - Cache I/O never fails the command; a probe miss or corrupt entry falls
//!   back to rendering and write-if-changed.

/// Render changed pages and icon sets, then write or check the build manual.
///
/// # Errors
///
/// Returns an error when a page, an icon set or an output file cannot be
/// rendered, read or written.
pub fn Fn(
	LandRoot: &Path,

	Catalog: &Catalog,

	Catalog_JSON: &str,

	DryRun: bool,

	Check: bool,
) -> Result<bool, String> {

	let Page_List = Pages::List(Catalog, Catalog_JSON)?;

	let Writing = !DryRun && !Check;

	let mut Changed = false;

	let Configuration =
		::Generator::Provenance::Digest::Configuration_Digest(&[
			("stage", "maintain-manual"),

			("root", Paths::Root),
		]);

	let Manager = Hosted::Stage::Cache::Manager_Of(LandRoot);

	if Writing {
		for Page in &Page_List {
			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-manual",

				&format!("page/{}", Page.At),

				crate::Run::Generator,
			)
			.With_Input(&Page.Digest)
			.With_Configuration(&Configuration);

			let Decision =
				Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					Hosted::Stage::Cache::Files_Current_At(LandRoot, Outputs)
				});

			let Cache = Decision.Cache();

			let Why = Decision.Why();

			if let Hosted::Stage::Cache::Probe::Hit(_) = Decision {
				Record_Documentation(
					Documentation_Kind::Manual_Page,

					Cache,

					Why,

					false,
				);

				continue;
			}

			let Text = Pages::Render_Page(Catalog, Catalog_JSON, Page)?;

			let Absolute = LandRoot.join(&Page.At);

			let Page_Changed = Write_Text(&Absolute, &Text)?;

			if Page_Changed {
				Changed = true;
			}

			Record_Documentation(
				Documentation_Kind::Manual_Page,

				Cache,

				Why,

				Page_Changed,
			);

			Record_File(
				&Manager,

				LandRoot,

				&Identity,

				"Maintain.Manual.Page",

				&Page.At,

				&Absolute,
			);
		}
	} else {
		for Page in &Page_List {
			let Text = Pages::Render_Page(Catalog, Catalog_JSON, Page)?;

			let Absolute = LandRoot.join(&Page.At);

			let Same = match Hosted::File::Same::Text(&Absolute, &Text) {
				Ok(Same) => Same,

				Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
					false
				},

				Err(Cause) => {
					return Err(format!("{}: {Cause}", Absolute.display()));
				},
			};

			if !Same {
				Changed = true;
			}
		}
	}

	for Directory in ["Profiles", "Flavors", "Shells"] {
		let Stale = Stale_Markdown(LandRoot, Directory, &Page_List)?;

		if !Stale.is_empty() {
			Changed = true;

			if Writing {
				for Path in Stale {
					std::fs::remove_file(&Path).map_err(|Cause| {
						format!("{}: {Cause}", Path.display())
					})?;
				}
			}
		}
	}

	for Icon_Entry in &Catalog.Icons {
		let Target_Dir = LandRoot.join(Paths::Icon_Dir(&Icon_Entry.Key));

		if Writing {
			let Source = LandRoot.join(&Icon_Entry.Source);

			let Source_Digest =
				Hosted::Digest::File::Fn(&Source).map_err(|Cause| {
					format!("icon source {}: {Cause}", Source.display())
				})?;

			let Input = Hosted::Stage::Digest_Parts(&[
				"land.manual-icon/1",

				crate::Run::Generator,

				&Icon_Entry.Key,

				&Icon_Entry.Source,

				&Source_Digest,
			]);

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-manual",

				&format!("icon/{}", Icon_Entry.Key),

				crate::Run::Generator,
			)
			.With_Input(&Input)
			.With_Configuration(&Configuration);

			let Decision =
				Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
					Hosted::Stage::Cache::Outputs_Current_At(LandRoot, Outputs)
				});

			let Cache = Decision.Cache();

			let Why = Decision.Why();

			if let Hosted::Stage::Cache::Probe::Hit(_) = Decision {
				Record_Documentation(
					Documentation_Kind::Manual_Icon,

					Cache,

					Why,

					false,
				);

				continue;
			}

			let Icon_Changed = !Icon::Fn::Ensure(
				LandRoot,

				Icon_Entry.Variant,

				&Target_Dir,

				"",

				Icon::Set::Mode::Write,
			)
			.map_err(|Cause| format!("icon {}: {Cause}", Icon_Entry.Key))?
			.Changed
			.is_empty();

			if Icon_Changed {
				Changed = true;
			}

			Record_Documentation(
				Documentation_Kind::Manual_Icon,

				Cache,

				Why,

				Icon_Changed,
			);

			if let Ok((Digest, _)) =
				Hosted::Digest::Tree::Directory(&Target_Dir)

			{
				let At = Paths::Icon_Dir(&Icon_Entry.Key);

				let Outputs = vec![Hosted::Stage::Cache::Output {
					At: At.clone(),

					Digest,
				}];

				let Output_Digest =
					Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Manual.Icon",

					&Identity,

					&Output_Digest,

					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record(
					&Manager, LandRoot, &Identity, &Marker,
				);
			}
		} else if !Icon::Fn::Ensure(
			LandRoot,
			Icon_Entry.Variant,
			&Target_Dir,
			"",
			Icon::Set::Mode::Check,
		)
		.map_err(|Cause| format!("icon {}: {Cause}", Icon_Entry.Key))?
		.Changed
		.is_empty()

		{
			Changed = true;
		}
	}

	Ok(Changed)
}

fn Record_File(
	Manager: &Hosted::Cache::Manager::Manager,

	LandRoot: &Path,

	Identity: &Hosted::Stage::Cache::Identity,

	Stage: &str,

	At: &str,

	Absolute: &Path,
) {

	let Ok(Digest) = Hosted::Digest::File::Fn(Absolute) else {
		return;
	};

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At: At.to_string(), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Stage,

		Identity,

		&Output_Digest,

		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record(Manager, LandRoot, Identity, &Marker);
}

fn Read_Existing(Path: &Path) -> Result<Option<String>, String> {

	match Hosted::Scan::File::Text(Path) {
		Ok(Text) => Ok(Some(Text.to_string())),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => Ok(None),

		Err(Cause) => Err(format!("{}: {Cause}", Path.display())),
	}
}

fn Write_Text(Path: &Path, Text: &str) -> Result<bool, String> {

	let Written = Hosted::File::WriteChanged::Fn(Path, Text)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	if Written {
		let _ = Hosted::Scan::Cache::Invalidate_Any(Path);
	}

	Ok(Written)
}

fn Stale_Markdown(
	LandRoot: &Path,

	Directory: &str,

	Page_List: &[Pages::Page],
) -> Result<Vec<PathBuf>, String> {

	let At = LandRoot.join(Paths::Root).join(Directory);

	let Prefix = PathBuf::from(Paths::Root).join(Directory);

	let Expected: BBTreeSet<String> = Page_List
		.iter()
		.filter_map(|Page| {
			let Path = PathBuf::from(&Page.At);

			if !Path.starts_with(&Prefix) {
				return None;
			}

			Path.file_name().map(|Name| Name.to_string_lossy().to_string())
		})
		.collect();

	let Entries = match std::fs::read_dir(&At) {
		Ok(Entries) => Entries,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(Vec::new());
		},

		Err(Cause) => return Err(format!("{}: {Cause}", At.display())),
	};

	let mut Stale: Vec<PathBuf> = Vec::new();

	for Entry in Entries {
		let Entry = M!((Entry) |> Context(At.display()))?;

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("md") {
			continue;
		}

		if Expected.contains(
			&Path
				.file_name()
				.map(|Each| Each.to_string_lossy().to_string())
				.unwrap_or_default(),
		) {
			continue;
		}

		let Text = Read_Existing(&Path)?.unwrap_or_default();

		if Text.lines().take(16).any(|Line| {
			Hosted::Provenance::Match::Fn(Line, crate::Generator_ID, None)
		}) {
			Stale.push(Path);
		}
	}

	Stale.sort();

	Ok(Stale)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use ::Icon;

use ::PerformanceDocumentation::{
	Kind as Documentation_Kind,
	Record as Record_Documentation,
};

use crate::{Model::Catalog, Pages, Paths};
