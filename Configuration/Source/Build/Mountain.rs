//! # Build::Mountain: Mountain's build composition, owned by Maintain
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, IsDev:bool) -> Result<(), String>`: run Mountain's ordered
//!   build pipeline from `Root`, emit generated tables into
//!   `Root/Configuration/Source/Generated`, and return the outcome.
//! - `Generated() -> PathBuf`: `Configuration/Source/Generated` under the
//!   Mountain root.
//! - `Out(<File>, <Text>)`: write one generated file through `Eliminate::Emit`
//!   (provenance + write-if-changed).
//! - `MUST` restore the process working directory after running (mechanism:
//!   saved cwd + restore on every exit path).
//!
//! ## Limits
//!
//! - Does not call `tauri_build::build()`; the Mountain build script keeps that
//!   call (Tauri's own build hook) after this composition returns.
//! - Does not resolve the environment or write Tauri config; the child modules
//!   own those.

use std::path::{Path, PathBuf};

use Compositional::Build::Build;

mod Cfg;

mod Environment;

mod Model;

mod Registry;

mod Tauri;

use Cfg::EmitCfgFlags;
use Environment::PrewarmEnvironment;
use Model::{
	EmitEditorModel,
	EmitTrackModel,
	VerifyClaims,
	VerifyProtocolAuthority,
};
use Registry::{
	EmitRouteRegistration,
	SettleExpandedRegistries,
	SettleRegistries,
};
use Tauri::{Configure_Tauri, Ensure_Extensions_Manifest};

/// The source-tree directory the generated tables are written to.
pub(super) const SourceGeneratedRoot:&str = "Configuration/Source/Generated";

/// The source-tree directory the generated tables are written to.
pub(super) fn Generated() -> PathBuf { PathBuf::from(SourceGeneratedRoot) }

/// Write one generated file into `Generated()` through the shared Emit stage.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
pub(super) fn Out(
	File:&str,

	Text:&str,
) -> Result<(), Box<dyn std::error::Error>> {
	Eliminate::Emit::Write(&Generated().join(File), Text, "Mountain Build")
		.map(|_| ())
		.map_err(|Each| -> Box<dyn std::error::Error> {
			Each.to_string().into()
		})
}

/// Run Mountain's ordered build pipeline from `Root`.
///
/// # Errors
///
/// Returns the failing stage's message when any emitter, directive emission or
/// manifest check fails.
pub fn Fn(Root:&Path, IsDev:bool) -> Result<(), String> {
	let Original = std::env::current_dir().map_err(|Each| Each.to_string())?;

	let Absolute = match Root.is_absolute() {
		true => Root.to_path_buf(),

		false => Original.join(Root),
	};

	std::env::set_current_dir(&Absolute).map_err(|Each| {
		format!("cannot enter {}: {Each}", Absolute.display())
	})?;

	let Outcome = Run(IsDev);

	let _ = std::env::set_current_dir(&Original);

	Outcome.map_err(|Each| Each.to_string())
}

/// The pipeline body, run from the Mountain root.
fn Run(IsDev:bool) -> Result<(), Box<dyn std::error::Error>> {
	if std::env::var("CARGO_FEATURE_WATER_GENERATED").is_ok() {
		let Generated =
			std::env::current_dir()?.join("Configuration").join("Generated");

		println!("cargo:rerun-if-changed={}", Generated.display());
	}

	let mut Directives = Build::New();

	crate::Identity::Emit::Fn(&mut Directives, &std::env::current_dir()?)?;

	let (Environment, Discovered) =
		Compositional::Environment::Resolve(&mut Directives)?;

	PrewarmEnvironment(&mut Directives, &Environment, &Discovered)?;

	EmitEditorModel(&mut Directives)?;

	EmitTrackModel(&mut Directives)?;

	EmitCfgFlags(&mut Directives)?;

	SettleExpandedRegistries(&mut Directives)?;

	EmitRouteRegistration(&mut Directives)?;

	SettleRegistries(&mut Directives)?;

	VerifyProtocolAuthority(&mut Directives)?;

	VerifyClaims()?;

	Configure_Tauri(&mut Directives, &Environment, IsDev)?;

	Directives.Watch("Proto/Vine.proto");

	Compositional::Environment::Emit_Tiers(
		&mut Directives,
		&Environment,
		&Compositional::Environment::Declared_Features(std::path::Path::new(
			"Cargo.toml",
		)),
	);

	Compositional::Environment::Emit_Profile(&mut Directives, &Environment);

	Compositional::Environment::Emit_Telemetry(&mut Directives, &Environment);

	Directives.Emit()?;

	Ensure_Extensions_Manifest();

	Ok(())
}
