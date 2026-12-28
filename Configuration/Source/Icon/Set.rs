//! # Icon::Set: generate and publish one icon variant set

use std::path::{Path, PathBuf};

/// How `Generate` treats the target directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {

	Write,

	Check,

	DryRun,
}

/// The ordered files Tauri's effective configuration consumes.
#[derive(Debug, Clone)]
pub struct Struct {

	pub Variant:crate::Icon::Variant::Enum,

	pub Directory:PathBuf,

	pub Files:Vec<String>,

	pub Bundle:Vec<String>,

	pub Tray:String,
}

/// The outcome of one generation or check.
#[derive(Debug, Clone)]
pub struct Report {

	pub Set:Struct,

	pub Changed:Vec<String>,
}

/// Generate the platform set from the selected Land-local SVG.
pub fn Generate(
	Source:&Path,

	Variant:crate::Icon::Variant::Enum,

	Output:&Path,

	Prefix:&str,

	Mode:Mode,
) -> Result<Report, String> {

	let Source_Text = std::fs::read_to_string(Source).map_err(|Cause| {
		format!("icon source {}: {Cause}", Source.display())
	})?;

	let SVG = crate::Icon::SVG::Render(&Source_Text, Variant)?;

	let Tree = crate::Icon::Raster::Tree(&SVG)?;

	let mut Entries:Vec<(String, Vec<u8>)> = Vec::new();

	for (Name, Size) in [
		("32x32.png", 32),

		("64x64.png", 64),

		("128x128.png", 128),

		("128x128@2x.png", 256),

		("icon.png", 512),

		("StoreLogo.png", 50),

		("Square30x30Logo.png", 30),

		("Square44x44Logo.png", 44),

		("Square71x71Logo.png", 71),

		("Square89x89Logo.png", 89),

		("Square107x107Logo.png", 107),

		("Square142x142Logo.png", 142),

		("Square150x150Logo.png", 150),

		("Square284x284Logo.png", 284),

		("Square310x310Logo.png", 310),
	] {
		Entries.push((
			Name.to_string(),

			crate::Icon::Raster::PNG(&crate::Icon::Raster::Image(
				&Tree, Size,
			)?)?,
		));
	}

	Entries.push((String::from("icon.ico"), crate::Icon::Raster::Ico(&Tree)?));

	Entries
		.push((String::from("icon.icns"), crate::Icon::Raster::Icns(&Tree)?));

	let Files:Vec<String> =
		Entries.iter().map(|(Name, _)| Name.clone()).collect();

	let Bundle:Vec<String> =
		["32x32.png", "128x128.png", "128x128@2x.png", "icon.icns", "icon.ico"]
			.iter()
			.map(|Name| Prefixed(Prefix, Name))
			.collect();

	let Set = Struct {
		Variant,

		Directory:Output.to_path_buf(),

		Files,

		Bundle,

		Tray:Prefixed(Prefix, "icon.png"),
	};

	let mut Changed = Vec::new();

	if Mode == Mode::Write {
		std::fs::create_dir_all(Output).map_err(|Cause| {
			format!("icon output {}: {Cause}", Output.display())
		})?;
	}

	for (Name, Bytes) in &Entries {
		let Target = Output.join(Name);

		let Existing = std::fs::read(&Target).ok();

		let Differs = Existing.as_deref() != Some(Bytes.as_slice());

		if Mode == Mode::DryRun {
			Changed.push(Name.clone());

			continue;
		}

		if Differs {
			Changed.push(Name.clone());

			if Mode == Mode::Write {
				std::fs::write(&Target, Bytes).map_err(|Cause| {
					format!("icon write {}: {Cause}", Target.display())
				})?;
			}
		}
	}

	Ok(Report { Set, Changed })
}

fn Prefixed(Prefix:&str, Name:&str) -> String {

	let Prefix = Prefix.trim_end_matches(['/', '\\']);

	if Prefix.is_empty() {
		Name.to_string()
	} else {
		format!("{Prefix}/{Name}")
	}
}
