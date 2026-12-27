//! # Icon::Workbench: the workbench product logo is the resolved Tauri icon
//!
//! ## Contract
//!
//! - `Relative`: `vs/workbench/browser/media/code-icon.svg`, the one compiled
//!   tree asset every workbench product-logo reference resolves to: the
//!   titlebar `.window-appicon:not(.codicon)` rule
//!   (`parts/titlebar/media/titlebarpart.css` ->
//!   `../../../media/code-icon.svg`), the welcome/onboarding/update/banner
//!   sheets, and the bundled workbench CSS Rest emits with
//!   `/Static/Application/...` URLs.
//! - `Render(LandRoot, Variant) -> Result<String, String>`: renders the variant
//!   with `Icon::SVG::Render`, the same art, accent and mark recipe the raster
//!   Tauri set uses.
//! - `Publish(LandRoot, Variant) -> Result<Vec<PathBuf>, String>`: overlays the
//!   rendered SVG on the build-owned copies: the prepared copy
//!   `Element/Rest/Target/Icon/code-icon.svg` Rest's tree pass reads, the
//!   compiled Rest tree `.../VSCode/out/<Relative>` (the source of
//!   `/Static/Application/vs/**` and of the Rest bundle), and any already
//!   materialized frontend or bundle copy that exists. Write-if-changed, so a
//!   repeat build keeps mtimes and content digests stable. Missing trees are
//!   skipped, never created.
//! - `Publish_Environment(LandRoot, Environment)`: resolves the variant with
//!   `Variant::Of_Environment`, so Build and Run publish the same icon Tauri
//!   receives for `bundle.icon` and `trayIcon`.
//!
//! ## Limits
//!
//! - Overlays the built copy only; the upstream
//!   `Dependency/.../src/vs/workbench/browser/media/code-icon.svg` stays
//!   untouched.
//! - Does not rasterise; the SVG is the vector the Tauri raster set was
//!   rendered from.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use crate::Icon::Variant::Enum as Variant;

/// The compiled-tree-relative product-logo asset.
pub const Relative:&str = "vs/workbench/browser/media/code-icon.svg";

/// The Land-root-relative prepared overlay Rest's tree pass reads.
pub const Prepared:&str = "Element/Rest/Target/Icon/code-icon.svg";

/// Render one variant's SVG with the same recipe as the Tauri icon set.
pub fn Render(LandRoot:&Path, Variant:Variant) -> Result<String, String> {
	let Source =
		LandRoot.join("Element").join("Mountain").join(Variant.Source_File());

	let Text = std::fs::read_to_string(&Source).map_err(|Cause| {
		format!("workbench icon source {}: {Cause}", Source.display())
	})?;

	crate::Icon::SVG::Render(&Text, Variant)
}

/// Resolve the variant from the build environment and publish its workbench
/// icon.
pub fn Publish_Environment(
	LandRoot:&Path,

	Environment:&HashMap<String, String>,
) -> Result<Vec<PathBuf>, String> {
	let Variant = match Environment.get("IconVariant") {
		Some(_) => Variant::Of_Environment(Environment),

		None => {
			Environment
				.get("LandBundleProfile")
				.and_then(|Name| Variant::Of_Profile(Name))
				.unwrap_or_else(|| Variant::Of_Environment(Environment))
		},
	};

	Publish(LandRoot, Variant)
}

/// Overlay one variant's rendered SVG on every existing build-owned copy.
pub fn Publish(
	LandRoot:&Path,

	Variant:Variant,
) -> Result<Vec<PathBuf>, String> {
	let SVG = Render(LandRoot, Variant)?;

	let mut Written:Vec<PathBuf> = Vec::new();

	// Rest's tree build/watch pass copies this prepared file over the compiled
	// tree after a compile, so a tree rebuilt outside Maintain keeps the icon.
	Write_If_Different(&LandRoot.join(Prepared), &SVG, true, &mut Written)?;

	let RestOut = LandRoot.join("Element/Rest/Target/Microsoft/VSCode/out");

	if RestOut.join("vs").is_dir() {
		Write_If_Different(&RestOut.join(Relative), &SVG, true, &mut Written)?;
	}

	// Existing materialized copies (dev runs, previous builds) are refreshed so
	// a run that does not re-materialize the frontend still shows the variant.
	for Existing in [
		"Element/Mountain/Target/frontend/Static/Application",
		"Element/Sky/Target/Static/Application",
	] {
		let Target = LandRoot.join(Existing).join(Relative);

		if Target.is_file() {
			Write_If_Different(&Target, &SVG, false, &mut Written)?;
		}
	}

	// Every bundle variant (`electron`, `browser`, `workbench`, `sessions`)
	// materializes its manifest files under `RestBundle/<variant>/`; refresh
	// each existing copy, not only the Electron one.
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
			let Target = Variant.join(Relative);

			if Target.is_file() {
				Write_If_Different(&Target, &SVG, false, &mut Written)?;
			}
		}
	}

	Ok(Written)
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
	if std::fs::read(Path).ok().as_deref() == Some(Bytes.as_bytes()) {
		return Ok(());
	}

	if Create {
		if let Some(Parent) = Path.parent() {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!("workbench icon dir {}: {Cause}", Parent.display())
			})?;
		}
	}

	std::fs::write(Path, Bytes).map_err(|Cause| {
		format!("workbench icon write {}: {Cause}", Path.display())
	})?;

	Written.push(Path.to_path_buf());

	Ok(())
}
