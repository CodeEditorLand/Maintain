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
//!   json,node_modules.asar}` exist as links (symlinks on Unix) to the Rest
//!   tree before Mountain compiles, so the embedded `frontendDist`
//!   (`../Sky/Target`) serves `/Static/Application/*` instead of falling back
//!   to `index.html`. Skips when `Sky/Target` does not exist; refuses when the
//!   Rest tree is missing `out/vs` (names the Rest server producer).
//! - `Ensure_Extensions_Manifest()`: panics when no Tauri `Host_Entry` places
//!   `extensions.manifest.json` or when that file is missing.
//! - `MUST` derive the host adapter (`Tauri-Server` for `Product=Server`,
//!   `Tauri` for `FileSystem`, `Tauri-Embed` for `Embedded`) and resource
//!   placements from `Build::Host::Resolve` over the compiled-in `Store::Host`
//!   / `Store::Host_Entry` defaults; the old `Knowledge.redb` read is retired
//!   (Store inference no longer supplies host rows).
//! - `MUST` watch `Cargo.toml`, `tauri.conf.json` and `tauri.conf.json5` as
//!   build inputs.
//! - Refuses a missing manifest before `tauri_build::build()` validates
//!   resource paths (mechanism: `panic!`).
//!
//! ## Limits
//!
//! - Leaves the configuration untouched when `tauri_build::is_dev()` holds.
//! - Does not verify that resource source files exist.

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

	Environment:&bbtree::unsync::BBTreeMap<String, String>,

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

	// The host adapter, frontendDist and resource map come from the one
	// resolver (`Build::Host::Resolve`): the CLI `--config` override and this
	// rewrite read the same host facts and cannot disagree. The host rows are
	// the compiled-in `Store::Host` / `Store::Host::Entry` defaults; the old
	// `Knowledge.redb` read is retired.
	let BinaryName = Compositional::Environment::Binary_Name(
		std::path::Path::new("Cargo.toml"),
	)
	.unwrap_or_else(|| String::from("Mountain"));

	let WorkbenchRoute = crate::Build::Host::Workbench_Route(&BinaryName);

	let Resolution = crate::Build::Host::Resolve(Environment, &WorkbenchRoute)?;

	let FrontendDist = Value::String(Resolution.FrontendDist.clone());

	match Tauri.get_mut("build") {
		Some(Build) => {
			match Build.as_object_mut() {
				Some(B) => {
					B.insert("frontendDist".into(), FrontendDist);
				},

				_ => {},
			}
		},

		None => {},
	}

	// Patch bundle.resources
	match Tauri.get_mut("bundle") {
		Some(Bundle) => {
			let mut Resources = serde_json::Map::new();

			for (Key, To) in &Resolution.Resources {
				Resources.insert(Key.clone(), Value::String(To.clone()));
			}

			let Resources = Value::Object(Resources);

			match Bundle.as_object_mut() {
				Some(B) => {
					B.insert("resources".into(), Resources);

					// A debug build is not shipped: a disk image of a dev
					// bundle costs minutes and fails whenever a previous
					// image is still mounted (`hdiutil: couldn't unmount
					// disk4 - Resource busy`). Build the .app only, and
					// leave the DMG to the release profiles.
					if M!(std::env::var("Debug") |> Default) == "true" {
						B.insert("targets".into(), serde_json::json!(["app"]));
					}
				},

				_ => {},
			}
		},

		None => {},
	}

	let Rendered = Tabular::JSON::Tabbed(&Tauri)?;

	// R23/R24: make sure the embedded frontendDist carries the workbench tree
	// before Mountain compiles, even when Sky's CopyVSCodeAssets did not run
	// (clean Sky/Target or a build that skipped beforeBuildCommand).
	Materialize_Static_Application()?;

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

/// Materialize `Sky/Target/Static/Application` from the Rest tree.
///
/// Embedded `frontendDist` (`../Sky/Target`) serves `/Static/Application/*`
/// from the embedded asset map; `Contents/Resources/Static/Application` alone
/// is never read by `tauri://localhost`. Links let Tauri's embedded walker and
/// the localhost plugin serve the Rest tree in place. Runs inside the Mountain
/// build script before compile, so `Sky/Target/Static/Application` exists
/// before Mountain compiles.
///
/// # Errors
///
/// Returns an error when the Rest tree is missing `out/vs` (run `Rest server`)
/// or when a link cannot be created.
fn Materialize_Static_Application() -> Result<(), Box<dyn std::error::Error>> {
	// Paths are relative to `Element/Mountain` (the build script cwd).
	let Target = std::path::Path::new("../Sky/Target");

	if !Target.is_dir() {
		return Ok(());
	}

	let Rest = std::path::Path::new("../Rest/Target/Microsoft/VSCode");

	let Vs = Rest.join("out/vs");

	if !Vs.is_dir() {
		return Err(format!(
			"Static/Application: Rest tree incomplete at {}: run Rest server \
			 before building Mountain",
			Vs.display()
		)
		.into());
	}

	let Application = Target.join("Static/Application");

	std::fs::create_dir_all(&Application)?;

	let Extensions = Rest.join("extensions");

	let Manifest = Rest.join("extensions.manifest.json");

	let Asar = Rest.join("node_modules.asar");

	// R23: the workbench reads `/Static/Application/product.json`; without this
	// link the embedded asset resolver falls back to `index.html`.
	let Product = Rest.join("product.json");

	let Links:[(&std::path::Path, &str); 5] = [
		(&Vs, "vs"),
		(&Extensions, "extensions"),
		(&Manifest, "extensions.manifest.json"),
		(&Asar, "node_modules.asar"),
		(&Product, "product.json"),
	];

	for (Source, Name) in Links {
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

		let Absolute = std::fs::canonicalize(Source)?;

		Link_Or_Copy(&Absolute, &Dest)?;
	}

	Ok(())
}

/// Links `Dest` to `Source`; copies on platforms without unprivileged symlinks.
#[cfg(unix)]
fn Link_Or_Copy(
	Source:&std::path::Path,

	Dest:&std::path::Path,
) -> std::io::Result<()> {
	std::os::unix::fs::symlink(Source, Dest)
}

/// Windows symlinks need privileges; copy the tree instead.
#[cfg(not(unix))]
fn Link_Or_Copy(
	Source:&std::path::Path,

	Dest:&std::path::Path,
) -> std::io::Result<()> {
	fn Copy_Tree(
		From:&std::path::Path,

		To:&std::path::Path,
	) -> std::io::Result<()> {
		if From.is_dir() {
			std::fs::create_dir_all(To)?;

			for Entry in std::fs::read_dir(From)? {
				let Entry = Entry?;

				Copy_Tree(&Entry.path(), &To.join(Entry.file_name()))?;
			}

			Ok(())
		} else {
			std::fs::copy(From, To).map(|_| ())
		}
	}

	Copy_Tree(Source, Dest)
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
