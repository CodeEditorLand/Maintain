//! # Icon::Workbench: the workbench product logo and theme-aware titlebar icons
//!
//! ## Contract
//!
//! - `Relative`: `vs/workbench/browser/media/code-icon.svg`, the generic
//!   product-logo asset the welcome/onboarding/update/banner sheets resolve.
//! - `Titlebar_Dark_Relative` / `Titlebar_Light_Relative`: the two titlebar
//!   icons the workbench theme switches between. The dark editor theme gets the
//!   variant's Land logo on a rounded white plate; the light editor theme gets
//!   the same logo on a rounded black plate. Both are square `64x64` viewBox
//!   SVGs with 12 units of padding around the logo so the plate stays visible
//!   at the titlebar's `16px` background size.
//! - `Render(LandRoot, Variant) -> Result<String, String>`: renders the generic
//!   product logo with `Icon::SVG::Render`, the same art, accent and mark
//!   recipe the raster Tauri set uses.
//! - `Render_Titlebar(LandRoot, Variant, Theme) -> Result<String, String>`:
//!   renders one theme variant with opaque role fills and the rounded plate.
//! - `Publish(LandRoot, Variant) -> Result<Vec<PathBuf>, String>`: overlays
//!   every rendered asset on the build-owned copies: the prepared copies
//!   `Element/Rest/Target/Icon/<file>` Rest's tree pass reads, the compiled
//!   Rest tree `.../VSCode/out/vs/workbench/browser/media/<file>` (the source
//!   of `/Static/Application/vs/**` and of the Rest bundle), and any already
//!   materialized frontend or bundle media directory that exists.
//!   Write-if-changed, so a repeat build keeps mtimes and content digests
//!   stable. Missing trees are skipped, never created.
//! - `Publish_Environment(LandRoot, Environment)`: resolves the variant with
//!   `Variant::Of_Environment`, so Build and Run publish the same icon Tauri
//!   receives for `bundle.icon` and `trayIcon`.
//!
//! ## Limits
//!
//! - Overlays the built copy only; the upstream
//!   `Dependency/.../src/vs/workbench/browser/media/code-icon.svg` stays
//!   untouched.
//! - Does not rasterise; the SVGs are the vectors the Tauri raster set was
//!   rendered from.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use crate::Icon::Variant::Enum as Variant;

/// The compiled-tree-relative generic product-logo asset.
pub const Relative:&str = "vs/workbench/browser/media/code-icon.svg";

/// The compiled-tree-relative titlebar icon for dark editor themes.
pub const Titlebar_Dark_Relative:&str =
	"vs/workbench/browser/media/titlebar-application-icon-dark.svg";

/// The compiled-tree-relative titlebar icon for light editor themes.
pub const Titlebar_Light_Relative:&str =
	"vs/workbench/browser/media/titlebar-application-icon-light.svg";

/// The Land-root-relative prepared overlay directory Rest's tree pass reads.
pub const Prepared_Directory:&str = "Element/Rest/Target/Icon";

/// The Land-root-relative prepared generic product-logo file.
pub const Prepared:&str = "Element/Rest/Target/Icon/code-icon.svg";

/// The file name of the generic product-logo asset.
pub const Code_Icon_File:&str = "code-icon.svg";

/// The file name of the dark-theme titlebar icon.
pub const Titlebar_Dark_File:&str = "titlebar-application-icon-dark.svg";

/// The file name of the light-theme titlebar icon.
pub const Titlebar_Light_File:&str = "titlebar-application-icon-light.svg";

/// The three generated workbench icon assets, in publication order.
pub const Files:&[&str] =
	&[Code_Icon_File, Titlebar_Dark_File, Titlebar_Light_File];

/// Which editor theme a titlebar icon is rendered for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
	/// Dark editor themes: the Land logo on a rounded white plate.
	Dark,

	/// Light editor themes: the Land logo on a rounded black plate.
	Light,
}

/// Render one variant's generic product logo with the Tauri icon recipe.
pub fn Render(LandRoot:&Path, Variant:Variant) -> Result<String, String> {
	let Source =
		LandRoot.join("Element").join("Mountain").join(Variant.Source_File());

	let Text = std::fs::read_to_string(&Source).map_err(|Cause| {
		format!("workbench icon source {}: {Cause}", Source.display())
	})?;

	crate::Icon::SVG::Render(&Text, Variant)
}

/// Render one theme's titlebar icon: the variant's Land logo on a rounded
/// plate, opaque so it stays legible at the titlebar's `16px` size.
pub fn Render_Titlebar(
	LandRoot:&Path,

	Variant:Variant,

	Theme:Theme,
) -> Result<String, String> {
	let Source =
		LandRoot.join("Element").join("Mountain").join(Variant.Source_File());

	let Text = std::fs::read_to_string(&Source).map_err(|Cause| {
		format!("titlebar icon source {}: {Cause}", Source.display())
	})?;

	// The white plate needs the dark mark; the black plate needs the light
	// mark. The Default variant's accent is the same dark ink, so on the black
	// plate it falls back to white to stay visible.
	let (Accent, Mark) = match Theme {
		Theme::Dark => {
			(String::from(Variant.Accent()), String::from("#151515"))
		},

		Theme::Light => {
			(
				match Variant {
					Variant::Default => String::from("#FFFFFF"),

					_ => String::from(Variant.Accent()),
				},
				String::from("#FFFFFF"),
			)
		},
	};

	let Recipe = crate::Icon::SVG::Recipe {
		Accent,

		Accent_Opacity:Some(String::from("1")),

		Mark_Fill:Mark,

		Mark_Opacity:String::from("1"),
	};

	let Logo = crate::Icon::SVG::Render_With(&Text, Variant, &Recipe)?;

	let Inner = Logo
		.strip_prefix("<svg")
		.and_then(|Rest| Rest.find('>').map(|At| &Rest[At + 1..]))
		.and_then(|Rest| Rest.strip_suffix("</svg>"))
		.ok_or_else(|| {
			String::from("titlebar icon: rendered SVG has no root")
		})?;

	let Plate = match Theme {
		Theme::Dark => "#FFFFFF",

		Theme::Light => "#000000",
	};

	let mut Out = String::new();

	Out.push_str(
		"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" \
		 viewBox=\"0 0 64 64\" fill=\"none\" shape-rendering=\"geometricPrecision\">\n",
	);

	let _ = write!(
		Out,
		"\t<rect width=\"64\" height=\"64\" rx=\"15\" fill=\"{Plate}\"></rect>\n"
	);

	// The template canvas is 1880 units square. `40 / 1880` fits the Land
	// logo into 40 of the 64 plate units and the 12-unit translation centres
	// it, leaving 12 units of plate padding on every side.
	Out.push_str("\t<g transform=\"translate(12 12) scale(0.021276596)\">");

	Out.push_str(Inner);

	Out.push_str("</g>\n</svg>\n");

	Ok(Out)
}

/// Render every workbench icon asset for one variant.
pub fn Assets(
	LandRoot:&Path,

	Variant:Variant,
) -> Result<Vec<(&'static str, String)>, String> {
	Ok(vec![
		(Code_Icon_File, Render(LandRoot, Variant)?),
		(Titlebar_Dark_File, Render_Titlebar(LandRoot, Variant, Theme::Dark)?),
		(
			Titlebar_Light_File,
			Render_Titlebar(LandRoot, Variant, Theme::Light)?,
		),
	])
}

/// Resolve the variant from the build environment and publish its workbench
/// icons.
pub fn Publish_Environment(
	LandRoot:&Path,

	Environment:&HashMap<String, String>,
) -> Result<Vec<PathBuf>, String> {
	Publish(
		LandRoot,
		match Environment.get("IconVariant") {
			Some(_) => Variant::Of_Environment(Environment),

			None => {
				Environment
					.get("LandBundleProfile")
					.and_then(|Name| Variant::Of_Profile(Name))
					.unwrap_or_else(|| Variant::Of_Environment(Environment))
			},
		},
	)
}

/// Overlay every rendered asset on every existing build-owned copy.
pub fn Publish(
	LandRoot:&Path,

	Variant:Variant,
) -> Result<Vec<PathBuf>, String> {
	let Assets = Assets(LandRoot, Variant)?;

	let mut Written:Vec<PathBuf> = Vec::new();

	// Rest's tree build/watch pass copies these prepared files over the
	// compiled tree after a compile, so a tree rebuilt outside Maintain keeps
	// the icons.
	let Prepared_Dir = LandRoot.join(Prepared_Directory);

	for (Name, SVG) in &Assets {
		Write_If_Different(&Prepared_Dir.join(*Name), SVG, true, &mut Written)?;
	}

	let RestOut = LandRoot.join("Element/Rest/Target/Microsoft/VSCode/out");

	if RestOut.join("vs").is_dir() {
		let Media = RestOut.join("vs/workbench/browser/media");

		for (Name, SVG) in &Assets {
			Write_If_Different(&Media.join(*Name), SVG, true, &mut Written)?;
		}
	}

	// Existing materialized copies (dev runs, previous builds) are refreshed
	// so a run that does not re-materialize the frontend still shows the
	// variant and the theme-aware titlebar icons.
	for Existing in [
		"Element/Mountain/Target/frontend/Static/Application",
		"Element/Sky/Target/Static/Application",
	] {
		Refresh_Existing(
			&LandRoot.join(Existing).join("vs/workbench/browser/media"),
			&Assets,
			&mut Written,
		)?;
	}

	// Every bundle variant (`electron`, `browser`, `workbench`, `sessions`)
	// materializes its manifest files under `RestBundle/<variant>/`; refresh
	// each existing media directory, not only the Electron one.
	for Existing in [
		"Element/Mountain/Target/frontend/RestBundle",
		"Element/Sky/Target/RestBundle",
	] {
		let Ok(Entries) = std::fs::read_dir(LandRoot.join(Existing)) else {
			continue;
		};

		let mut Variants:Vec<PathBuf> = Entries
			.flatten()
			.map(|Each| Each.path())
			.filter(|Each| Each.is_dir())
			.collect();

		Variants.sort();

		for Variant in Variants {
			Refresh_Existing(
				&Variant.join("vs/workbench/browser/media"),
				&Assets,
				&mut Written,
			)?;
		}
	}

	Ok(Written)
}

/// Refresh every asset in one existing media directory; never create a tree.
fn Refresh_Existing(
	Media:&Path,

	Assets:&[(&'static str, String)],

	Written:&mut Vec<PathBuf>,
) -> Result<(), String> {
	if !Media.is_dir() {
		return Ok(());
	}

	for (Name, SVG) in Assets {
		Write_If_Different(&Media.join(*Name), SVG, false, Written)?;
	}

	Ok(())
}

/// Write `Bytes` to `Path` when the bytes differ; `Create` makes missing
/// parents for build-owned outputs, while existing-copy refresh never creates a
/// tree.
fn Write_If_Different(
	Path:&Path,

	Bytes:&str,

	Create:bool,

	Written:&mut Vec<PathBuf>,
) -> Result<(), String> {
	if !Create {
		if let Some(Parent) = Path.parent() {
			if !Parent.exists() {
				return Err(format!(
					"workbench icon write {}: parent directory {} is absent",
					Path.display(),
					Parent.display()
				));
			}
		}
	}

	let Changed =
		Hosted::File::WriteChanged::Fn(Path, Bytes).map_err(|Cause| {
			format!("workbench icon write {}: {Cause}", Path.display())
		})?;

	if Changed {
		Written.push(Path.to_path_buf());
	}

	Ok(())
}

use std::fmt::Write as _;
