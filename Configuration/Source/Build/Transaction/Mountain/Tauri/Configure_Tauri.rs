//! # Build::Transaction::Mountain::Tauri::Configure_Tauri: Mutate the Tauri configuration for the active tier scheme and set the

use std::fs::read_to_string;
use serde::Serialize;
use serde_json::Value;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Configure_Tauri;
use crate::Build::Transaction::Mountain::Tauri::Materialize_Static_Application_At::Fn as Materialize_Static_Application_At;
use crate::Build::Transaction::Mountain::Tauri::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Tauri::Copy_Or_Replace::Fn as Copy_Or_Replace;
use crate::Build::Transaction::Mountain::Tauri::Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Mutate the Tauri configuration for the active tier scheme and set the
/// package version, watching every input the configuration depends on.
///
/// # Errors
///
/// Returns an error when the package version cannot be read, the config file
/// cannot be read or parsed, or the rewritten file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,

	_Environment:&bbtree::unsync::BBTreeMap<String, String>,

	IsDev:bool,
) -> Result<(), Box<dyn std::error::Error>> {
	if IsDev {
		return Ok(());
	}

	let Version = Compositional::Environment::Manifest::Package_Boilerplate::Fn(Directives)?;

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
	// override (`Build::Driver::CLI::Stage::TauriConfigOverride::Fn`, from `Build::Resolution::Host::Resolve::Fn`)
	// carries it and Tauri hands the merged config to this build script and to
	// `generate_context!` through `TAURI_CONFIG`. Writing it here made the
	// tracked file churn with every variant and let a previous variant's
	// resource map merge into the next build.

	let Rendered = Tabular::Record::JSON::Encode::Tabbed::Fn(&Tauri)?;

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
