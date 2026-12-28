//! # Manual::Write: render every page and icon set, then write or check them

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::{
	Icon,
	Manual::{JSON::Fn as JSON, Model::Catalog, Paths, Render},
};

/// Render, write or check the complete build manual.
///
/// # Errors
///
/// Returns an error when a page, the JSON index, an icon set or an output file
/// cannot be rendered, read or written.
pub fn Fn(
	LandRoot:&Path,

	Catalog:&Catalog,

	DryRun:bool,

	Check:bool,
) -> Result<bool, String> {

	let mut Files:BBTreeMap<PathBuf, String> = BBTreeMap::new();

	Files.insert(PathBuf::from(Paths::Readme), Render::Index(Catalog)?);

	Files.insert(PathBuf::from(Paths::Profiles), Render::Profiles(Catalog)?);

	Files.insert(PathBuf::from(Paths::Flavors), Render::Flavors(Catalog)?);

	Files.insert(PathBuf::from(Paths::Shells), Render::Shells(Catalog)?);

	Files.insert(PathBuf::from(Paths::Presets), Render::Presets(Catalog)?);

	Files.insert(PathBuf::from(Paths::Reactor), Render::Reactor(Catalog)?);

	Files.insert(PathBuf::from(Paths::JSON), JSON(Catalog)?);

	for Profile in &Catalog.Profiles {
		Files.insert(
			PathBuf::from(Paths::Profile_Path(&Profile.Name)),

			Render::Profile(Catalog, Profile)?,
		);
	}

	for Flavor in &Catalog.Flavors {
		Files.insert(
			PathBuf::from(Paths::Flavor_Path(&Flavor.Name)),

			Render::Flavor(Catalog, Flavor)?,
		);
	}

	for Shell in &Catalog.Shells {
		Files.insert(
			PathBuf::from(Paths::Shell_Path(&Shell.Name)),

			Render::Shell(Catalog, Shell)?,
		);
	}

	let Writing = !DryRun && !Check;

	let mut Changed = false;

	for (Relative, Text) in &Files {
		let Absolute = LandRoot.join(Relative);

		match Read_Existing(&Absolute)? {
			Some(Existing) if Existing == *Text => {},

			_ => {
				Changed = true;

				if Writing {
					Write_Text(&Absolute, Text)?;
				}
			},
		}
	}

	for Directory in ["Profiles", "Flavors", "Shells"] {
		let Stale = Stale_Markdown(LandRoot, Directory, &Files)?;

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

	let Mode = match Writing {
		true => Icon::Set::Mode::Write,

		false => Icon::Set::Mode::Check,
	};

	for Icon_Entry in &Catalog.Icons {
		if !Icon::Fn::Ensure(
			LandRoot,

			Icon_Entry.Variant,

			&LandRoot.join(Paths::Icon_Dir(&Icon_Entry.Key)),

			"",

			Mode,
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

fn Read_Existing(Path:&Path) -> Result<Option<String>, String> {

	match std::fs::read_to_string(Path) {
		Ok(Text) => Ok(Some(Text)),

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => Ok(None),

		Err(Cause) => Err(format!("{}: {Cause}", Path.display())),
	}
}

fn Write_Text(Path:&Path, Text:&str) -> Result<(), String> {

	if let Some(Parent) = Path.parent() {
		M!((std::fs::create_dir_all(Parent)) |> Context(Parent.display()))?;
	}

	M!((std::fs::write(Path, Text)) |> Context(Path.display()))
}

fn Stale_Markdown(
	LandRoot:&Path,

	Directory:&str,

	Files:&BBTreeMap<PathBuf, String>,
) -> Result<Vec<PathBuf>, String> {

	let At = LandRoot.join(Paths::Root).join(Directory);

	let Prefix = PathBuf::from(Paths::Root).join(Directory);

	let Expected:BBTreeSet<String> = Files
		.keys()
		.filter(|Path| Path.starts_with(&Prefix))
		.filter_map(|Path| Path.file_name())
		.map(|Name| Name.to_string_lossy().to_string())
		.collect();

	let Entries = match std::fs::read_dir(&At) {
		Ok(Entries) => Entries,

		Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
			return Ok(Vec::new());
		},

		Err(Cause) => return Err(format!("{}: {Cause}", At.display())),
	};

	let mut Stale:Vec<PathBuf> = Vec::new();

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
			Hosted::Provenance::Match::Fn(
				Line,

				crate::Manual::Generator_ID,

				None,
			)
		}) {
			Stale.push(Path);
		}
	}

	Stale.sort();

	Ok(Stale)
}
