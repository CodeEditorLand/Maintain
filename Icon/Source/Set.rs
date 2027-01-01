//! # Icon::Set: generate and publish one icon variant set

/// Validates one IconSet row: Tray is required.
pub fn Validate_IconSet(Body: &IconSet) -> Result<(), String> {

	if Body.Tray.trim().is_empty() {
		return Err(String::from("IconIconSet: Tray is required"));
	}

	Ok(())
}

// Canonical IconIconSet Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	IconSetKind,

	"IconIconSet",

	IconSet,

	Columns = ["Variant", "Directory", "Files", "Bundle", "Tray"],

	Validate = Validate_IconSet
);

/// Canonical Container row for one IconSet.
pub type IconSetContainer = Carrier::Row<IconSetKind>;

impl IconSet {

	/// Wraps this IconSet row as one canonical Container row.
	pub fn As_Container(&self) -> IconSetContainer {
		IconSetContainer::From_Body(
			format!("IconIconSet:{}", self.Tray),

			self.clone(),
		)
	}
}

// Canonical IconReport Container kind (`Body = Report`).
Carrier::Define_Container_Kind!(
	ReportKind,

	"IconReport",

	Report,

	Columns = ["Set", "Changed"]
);

/// Canonical Container row for one Report.
pub type ReportContainer = Carrier::Row<ReportKind>;

impl Report {

	/// Wraps this Report row as one canonical Container row.
	pub fn As_Container(&self) -> ReportContainer {
		ReportContainer::From_Body(String::from("IconReport"), self.clone())
	}
}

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
pub struct IconSet {

	pub Variant: crate::Variant::IconVariant,

	pub Directory: PathBuf,

	pub Files: Vec<String>,

	pub Bundle: Vec<String>,

	pub Tray: String,
}

/// The outcome of one generation or check.
#[derive(Debug, Clone)]
pub struct Report {

	pub Set: IconSet,

	pub Changed: Vec<String>,
}

/// Generate the platform set from the selected Land-local SVG.
pub fn Generate(
	Source: &Path,

	Variant: crate::Variant::IconVariant,

	Output: &Path,

	Prefix: &str,

	Mode: Mode,
) -> Result<Report, String> {

	let Source_Text = Hosted::Scan::File::Text(Source).map_err(|Cause| {
		format!("icon source {}: {Cause}", Source.display())
	})?;

	let SVG = crate::SVG::Render(&Source_Text, Variant)?;

	let Tree = crate::Raster::Tree(&SVG)?;

	let mut Entries: Vec<(String, Vec<u8>)> = Vec::new();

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

			crate::Raster::PNG(&crate::Raster::Image(&Tree, Size)?)?,
		));
	}

	Entries.push((String::from("icon.ico"), crate::Raster::Ico(&Tree)?));

	Entries.push((String::from("icon.icns"), crate::Raster::Icns(&Tree)?));

	let Files: Vec<String> =
		Entries.iter().map(|(Name, _)| Name.clone()).collect();

	let Bundle: Vec<String> =
		["32x32.png", "128x128.png", "128x128@2x.png", "icon.icns", "icon.ico"]
			.iter()
			.map(|Name| Prefixed(Prefix, Name))
			.collect();

	let Set = IconSet {
		Variant,

		Directory: Output.to_path_buf(),

		Files,

		Bundle,

		Tray: Prefixed(Prefix, "icon.png"),
	};

	let mut Changed = Vec::new();

	for (Name, Bytes) in &Entries {
		let Target = Output.join(Name);

		let Differs = !Hosted::File::Same::Fn(&Target, Bytes.as_slice());

		if Mode == Mode::DryRun {
			Changed.push(Name.clone());

			continue;
		}

		if Differs {
			Changed.push(Name.clone());

			if Mode == Mode::Write {
				Hosted::File::WriteChangedBytes::Fn(&Target, Bytes).map_err(
					|Cause| format!("icon write {}: {Cause}", Target.display()),
				)?;
			}
		}
	}

	Ok(Report { Set, Changed })
}

fn Prefixed(Prefix: &str, Name: &str) -> String {

	let Prefix = Prefix.trim_end_matches(['/', '\\']);

	if Prefix.is_empty() {
		Name.to_string()
	} else {
		format!("{Prefix}/{Name}")
	}
}
