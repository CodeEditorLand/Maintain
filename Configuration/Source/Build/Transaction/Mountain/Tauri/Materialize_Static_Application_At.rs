//! # Build::Transaction::Mountain::Tauri::Materialize_Static_Application_At: Materialize the private frontend (`Target/frontend`) from `Sky/Target` and

use std::fs::read_to_string;
use serde::Serialize;
use serde_json::Value;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Materialize_Static_Application_At;
use crate::Build::Transaction::Mountain::Tauri::Configure_Tauri::Fn as Configure_Tauri;
use crate::Build::Transaction::Mountain::Tauri::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Tauri::Copy_Or_Replace::Fn as Copy_Or_Replace;
use crate::Build::Transaction::Mountain::Tauri::Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Materialize the private frontend (`Target/frontend`) from `Sky/Target` and
/// the Rest tree.
///
/// Embedded `frontendDist` (`Target/frontend`) serves `/Static/Application/*`
/// from the embedded asset map; `Contents/Resources/Static/Application` alone
/// is never read by `tauri://localhost`. Both the `Tauri` and `Tauri-Embed`
/// hosts embed `Target/frontend`, so the localhost plugin and the asset
/// protocol read the same map. The directory is a private copy of the Astro
/// output (`../Sky/Target` minus `Static`) plus the Rest tree's
/// `Static/Application/{vs,extensions,extensions.manifest.json,node_modules.
/// asar,product.json}`, `Static/{node_modules,node_modules.asar,extensions,
/// extensions.manifest.json}` and the Worker runtime, copied as real files.
/// Runs inside the Mountain build script before compile, so `Target/frontend`
/// exists before Mountain compiles; a concurrent Sky rebuild (Astro wipes
/// `../Sky/Target`) cannot remove the files `tauri-codegen` embeds during the
/// compile.
///
/// # Errors
///
/// Returns an error when the Rest tree is missing `out/vs` (run `Rest server`)
/// or when a file cannot be copied.
pub(crate) fn Fn(
	Base:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	// `Base` is `Element/Mountain`: the build script passes `.` (its cwd), and
	// the CLI passes the absolute directory before Tauri validates
	// `frontendDist`. Paths are built from `Base` so both callers agree.
	let Source = Base.join("../Sky/Target");

	if !Source.is_dir() {
		return Ok(());
	}

	let Rest = Base.join("../Rest/Target/Microsoft/VSCode");

	let Vs = Rest.join("out/vs");

	if !Vs.is_dir() {
		return Err(format!(
			"Static/Application: Rest tree incomplete at {}: run Rest server \
			 before building Mountain",
			Vs.display()
		)
		.into());
	}

	let Target = Base.join("Target/frontend");

	std::fs::create_dir_all(&Target)?;

	for Entry in std::fs::read_dir(&Source)? {
		let Entry = Entry?;

		// `Static` is assembled from the Rest tree below; the Astro output's
		// other entries are the page shell.
		if Entry.file_name() == "Static" {
			continue;
		}

		Copy_Or_Replace(&Entry.path(), &Target.join(Entry.file_name()))?;
	}

	let Application = Target.join("Static/Application");

	std::fs::create_dir_all(&Application)?;

	let Extensions = Rest.join("extensions");

	let Manifest = Rest.join("extensions.manifest.json");

	let Asar = Rest.join("node_modules.asar");

	// R23: the workbench reads `/Static/Application/product.json`; without this
	// link the embedded asset resolver falls back to `index.html`.
	let Product = Rest.join("product.json");

	for (Source, Name) in {
		let Eliminated:[(&std::path::Path, &str); 5] = [
			(&Vs, "vs"),
			(&Extensions, "extensions"),
			(&Manifest, "extensions.manifest.json"),
			(&Asar, "node_modules.asar"),
			(&Product, "product.json"),
		];

		Eliminated
	} {
		if !Source.exists() {
			continue;
		}

		let Dest = Application.join(Name);

		if let Ok(Metadata) = std::fs::symlink_metadata(&Dest) {
			if Metadata.is_dir() && !Metadata.file_type().is_symlink() {
				std::fs::remove_dir_all(&Dest)?;
			} else {
				std::fs::remove_file(&Dest)?;
			}
		}

		Copy_Or_Replace(&std::fs::canonicalize(Source)?, &Dest)?;
	}

	// The workbench's `importAMDNodeModule` resolves `vs/../../node_modules` or
	// `vs/../../node_modules.asar` (when `platform.isElectron`, which the
	// preload shim reports) from `_VSCODE_FILE_ROOT` (`/Static/Application/`) →
	// `/Static/node_modules[.asar]`; link the Rest tree's full `node_modules`
	// there under both names so `@xterm/xterm` and its addons load (the tree's
	// `node_modules.asar` only carries `@xterm/xterm`; without the full link
	// the addon requests fall back to index.html: "Unexpected token '<'").
	// The renderer's `ExtensionsScannerService` scans `builtinExtensionsPath`
	// = `FileAccess.asFileUri("") + "/../extensions"` → `/Static/extensions`
	// (the builtin extensions list); link the Rest tree's `extensions` there
	// too, otherwise builtin extensions scan as zero (no file icons, no
	// themes).
	let NodeModules = Rest.join("node_modules");

	let StaticLinks:[(&std::path::Path, &str); 4] = [
		(&NodeModules, "Static/node_modules"),
		(&NodeModules, "Static/node_modules.asar"),
		(&Rest.join("extensions"), "Static/extensions"),
		(
			&Rest.join("extensions.manifest.json"),
			"Static/extensions.manifest.json",
		),
	];

	for (Source, Name) in StaticLinks {
		if !Source.exists() {
			continue;
		}

		let Dest = Target.join(Name);

		if let Ok(Metadata) = std::fs::symlink_metadata(&Dest) {
			if Metadata.is_dir() && !Metadata.file_type().is_symlink() {
				std::fs::remove_dir_all(&Dest)?;
			} else {
				std::fs::remove_file(&Dest)?;
			}
		}

		Copy_Or_Replace(&std::fs::canonicalize(Source)?, &Dest)?;
	}

	// Worker runtime under the frontend root: the page loads `/Worker.js`,
	// `/Worker/CSS/Load.js`, `/Worker/Policy.js`, `/Worker/Register.js` and
	// `/Telemetry/Bridge.js` from it (embedded via `frontendDist`, or served
	// from Resources on the disk host).
	let Worker = Base.join("../Worker/Target");

	let WorkerLinks:[(&std::path::Path, &str); 3] = [
		(&Worker.join("Worker.js"), "Worker.js"),
		(&Worker.join("Worker"), "Worker"),
		(&Worker.join("Telemetry"), "Telemetry"),
	];

	for (Source, Name) in WorkerLinks {
		if !Source.exists() {
			continue;
		}

		let Dest = Target.join(Name);

		if let Ok(Metadata) = std::fs::symlink_metadata(&Dest) {
			if Metadata.is_dir() && !Metadata.file_type().is_symlink() {
				std::fs::remove_dir_all(&Dest)?;
			} else {
				std::fs::remove_file(&Dest)?;
			}
		}

		Copy_Or_Replace(&std::fs::canonicalize(Source)?, &Dest)?;
	}

	Ok(())
}
