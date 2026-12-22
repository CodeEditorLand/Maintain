//! # Build/Tauri: Tauri configuration handoff
//!
//! ## Contract
//!
//! - `Configure_Tauri(<Directives>, <Environment>) -> Result<(), Box<dyn
//!   std::error::Error>>`: mutates the Tauri configuration for the active tier
//!   scheme, sets the package version, materializes
//!   `Sky/Target/Static/Application` from the Rest tree, and writes the file
//!   back.
//! - `Materialize_Static_Application()`: ensures
//!   `Element/Sky/Target/Static/Application/{vs,extensions,extensions.manifest.
//!   json,node_modules.asar,product.json}` and `Sky/Target/Static/node_modules`
//!   (the `importAMDNodeModule` root: `_VSCODE_FILE_ROOT` +
//!   `vs/../../node_modules`) exist as real files copied from the Rest tree
//!   before Mountain compiles, so the embedded `frontendDist` (`../Sky/Target`)
//!   serves `/Static/Application/*` and `/Static/node_modules/*` instead of
//!   falling back to `index.html`. No symlinks: the bundle is self-contained
//!   and a link into another Element's `Target` would dangle when that tree is
//!   cleaned. Skips when `Sky/Target` does not exist; refuses when the Rest
//!   tree is missing `out/vs` (names the Rest server producer).
//! - `Ensure_Extensions_Manifest()`: panics when no Tauri `Host_Entry` places
//!   `extensions.manifest.json` or when that file is missing.
//! - `MUST` leave the build-variant shape (`build.frontendDist`,
//!   `bundle.resources`) out of the tracked `tauri.conf.json`: the CLI
//!   `--config` override (`Build::Host::Resolve`) carries it and Tauri passes
//!   the merged config through `TAURI_CONFIG` to the build script and
//!   `generate_context!`.
//! - `MUST` watch `Cargo.toml`, `tauri.conf.json` and `tauri.conf.json5` as
//!   build inputs.
//! - Refuses a missing manifest before `tauri_build::build()` validates
//!   resource paths (mechanism: `panic!`).
//!
//! ## Limits
//!
//! - Leaves the configuration untouched when `tauri_build::is_dev()` holds.
//! - Does not verify that resource source files exist.
//! - Does not select `tauri.conf.prod.json`: the tracked `tauri.conf.json` is
//!   the base config and the per-host `--config` override carries the
//!   effective release and dev shape.

use std::fs::read_to_string;

use serde::Serialize;
use serde_json::Value;

use super::*;

/// Mutate the Tauri configuration for the active tier scheme and set the
/// package version, watching every input the configuration depends on.
///
/// # Errors
///
/// Returns an error when the package version cannot be read, the config file
/// cannot be read or parsed, or the rewritten file cannot be written.
pub(super) fn Configure_Tauri(
	Directives:&mut Build,

	_Environment:&bbtree::unsync::BBTreeMap<String, String>,

	IsDev:bool,
) -> Result<(), Box<dyn std::error::Error>> {
	if IsDev {
		return Ok(());
	}

	let Version = Compositional::Environment::Package_Boilerplate(Directives)?;

	Directives.Watch("tauri.conf.json");

	Directives.Watch("tauri.conf.json5");

	let File = if std::path::Path::new("tauri.conf.json5").exists() {
		"tauri.conf.json5"
	} else {
		"tauri.conf.json"
	};

	let Content = read_to_string(File)?;

	let mut Tauri:Value = M!(Take_Ok_Or(
		json5::from_str(&Content),
		Value,
		_,
		serde_json::from_str(&Content)?
	));

	match Tauri.get_mut("version") {
		Some(Entry) => {
			*Entry = Value::String(Version.clone());
		},

		None => {},
	}

	// The build-variant shape (`build.frontendDist`, `bundle.resources`) is
	// NOT written into the tracked `tauri.conf.json`: the CLI `--config`
	// override (`Build::CLI::TauriConfigOverride`, from `Build::Host::Resolve`)
	// carries it and Tauri hands the merged config to this build script and to
	// `generate_context!` through `TAURI_CONFIG`. Writing it here made the
	// tracked file churn with every variant and let a previous variant's
	// resource map merge into the next build.

	let Rendered = Tabular::JSON::Tabbed(&Tauri)?;

	// R23/R24: make sure the embedded frontendDist carries the workbench tree
	// before Mountain compiles, even when Sky's CopyVSCodeAssets did not run
	// (clean Sky/Target or a build that skipped beforeBuildCommand).
	Materialize_Static_Application_At(std::path::Path::new("."))?;

	// R24 ordering: `tauri.conf.json` is watched by the build script, so
	// rewriting identical bytes would bump its mtime on every build, re-run
	// the build script and force Cargo to recompile Mountain each time. Write
	// only when the effective config actually changed.
	if std::fs::read_to_string(File).ok().as_deref() != Some(Rendered.as_str())
	{
		std::fs::write(File, Rendered)?;
	}

	Ok(())
}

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
fn Materialize_Static_Application_At(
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

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// `frontendDist`. Tauri validates the asset directory before Cargo runs the
/// Mountain build script, so the CLI must prepare the private frontend after
/// Sky has built `Sky/Target` and before it starts `tauri build`. The build
/// script refreshes the same directory during compilation.
pub(super) fn Prepare_Frontend(
	LandRoot:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	Materialize_Static_Application_At(&LandRoot.join("Element/Mountain"))
}

/// Copies `Source` to `Dest` as real files; never creates a symlink.
///
/// A symlink into another Element's `Target` is not a bundle: it dangles as
/// soon as that tree is cleaned, and a `.app` that leaves the repo cannot
/// resolve it. The copy is incremental - a file whose destination already has
/// the same size and mtime is left alone - so a rebuild does not rewrite an
/// unchanged tree.
fn Copy_Or_Replace(
	Source:&std::path::Path,

	Dest:&std::path::Path,
) -> std::io::Result<()> {
	let Metadata = std::fs::symlink_metadata(Source)?;

	// A stale symlink at the destination is removed first: `create_dir_all`
	// and `copy` would otherwise follow it and write through to its target.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if Existing.file_type().is_symlink() {
			std::fs::remove_file(Dest)?;
		}
	}

	if Metadata.is_dir() {
		std::fs::create_dir_all(Dest)?;

		for Entry in std::fs::read_dir(Source)? {
			let Entry = Entry?;

			Copy_Or_Replace(&Entry.path(), &Dest.join(Entry.file_name()))?;
		}

		return Ok(());
	}

	// A destination that exists as a directory (a stale layout) is replaced,
	// not merged into.
	if let Ok(Existing) = std::fs::symlink_metadata(Dest) {
		if Existing.is_dir() && !Existing.file_type().is_symlink() {
			std::fs::remove_dir_all(Dest)?;
		}
	}

	if let (Ok(Src), Ok(Dst)) =
		(std::fs::metadata(Source), std::fs::metadata(Dest))
	{
		if Src.len() == Dst.len() && Src.modified().ok() == Dst.modified().ok()
		{
			return Ok(());
		}
	}

	std::fs::copy(Source, Dest).map(|_| ())
}

/// Refuse a missing `extensions.manifest.json` before `tauri_build::build()`
/// validates resource paths.
///
/// The manifest is a `Rest server` artefact: Rest writes it into its tree from
/// the extensions it placed. A consumer does not fabricate a stub into another
/// Element's `Target` - that hides a missing producer run behind an empty list
/// and makes the two owners disagree. The build stops by name instead, naming
/// the producer to run.
///
/// # Panics
///
/// Panics when no Tauri `Host_Entry` places `extensions.manifest.json` or when
/// the manifest file does not exist at its resolved path.
pub(super) fn Ensure_Extensions_Manifest() {
	let Entries = Store::Host::Entry::Defaults();

	let Entry = M!(Let_Some(
		Entries.iter().find(|Each| {
			Each.Host == "Tauri" && Each.To == "extensions.manifest.json"
		}),
		Entry,
		{
			panic!(
				"no Tauri Host_Entry places extensions.manifest.json in the \
				 compiled-in host facts"
			);
		}
	));

	let Manifest =
		std::path::PathBuf::from(crate::Build::Host::Resource_Key(&Entry.From));

	if !Manifest.exists() {
		panic!(
			"extensions.manifest.json is missing at {}: run `Rest server` (or \
			 `Maintain Build`) before building Mountain; the build does not \
			 fabricate a stub into another Element's Target",
			Manifest.display()
		);
	}
}
