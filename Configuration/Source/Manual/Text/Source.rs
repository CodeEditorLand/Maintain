//! # Manual::Text::Source: load the authored per-build text files

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

/// The authored template root, relative to the Land root.
pub const Root:&str = "Element/Maintain/Configuration/Source/Manual/Text";

/// The suffix every authored page source uses.
pub const Suffix:&str = ".md.template";

/// Load every authored page source, keyed by the page key the renderer reads.
///
/// # Errors
///
/// Returns an error when a source directory or file cannot be read.
pub fn Fn(LandRoot:&Path) -> Result<BBTreeMap<String, String>, String> {
	let Base = LandRoot.join(Root);

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	for (File, Key) in [
		("Index.md.template", "Index"),
		("Profiles.md.template", "Profiles"),
		("Flavors.md.template", "Flavors"),
		("Shells.md.template", "Shells"),
		("Presets.md.template", "Presets"),
		("Reactor.md.template", "Reactor"),
	] {
		let At = Base.join(File);

		if At.is_file() {
			Out.insert(Key.to_string(), Read(&At)?);
		}
	}

	for (Directory, Prefix) in
		[("Profiles", "Profiles"), ("Flavors", "Flavors"), ("Shells", "Shells")]
	{
		let At = Base.join(Directory);

		let Entries = match std::fs::read_dir(&At) {
			Ok(Entries) => Entries,

			Err(Cause) if Cause.kind() == std::io::ErrorKind::NotFound => {
				continue;
			},

			Err(Cause) => {
				return Err(format!("{}: {Cause}", At.display()));
			},
		};

		for Entry in Entries {
			let Entry =
				Entry.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			let Name = Entry.file_name().to_string_lossy().to_string();

			let Some(Stem) = Name.strip_suffix(Suffix) else {
				continue;
			};

			if !Entry.path().is_file() {
				continue;
			}

			Out.insert(format!("{Prefix}/{Stem}"), Read(&Entry.path())?);
		}
	}

	Ok(Out)
}

fn Read(Path:&Path) -> Result<String, String> {
	std::fs::read_to_string(Path)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))
}
