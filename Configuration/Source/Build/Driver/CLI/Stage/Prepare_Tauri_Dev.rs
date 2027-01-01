//! # Build::Driver::CLI::Stage::Prepare_Tauri_Dev: prepare everything `pnpm tauri dev` needs before it starts

/// Prepare the development child's host shape and return the CLI arguments
/// (`--config`, override JSON) to append to `pnpm tauri dev`.
///
/// This is the one sequence shared by `Run::Setup::CLI::Launch::Execute` and
/// `Run::Lifecycle::Process::Orchestrate`: clear Tauri's additive resource copy
/// destination, build Sky pages and materialize the embedded frontend, render
/// the resolved variant's icon set, and build the per-host `--config` override
/// carrying `frontendDist`, `bundle.resources`, `bundle.icon` and the tray
/// icon.
///
/// # Errors
///
/// Returns the underlying build error when clearing the stale destination,
/// preparing the frontend, rendering the icon set or resolving the override
/// fails.
pub(crate) fn Fn(
	LandRoot:&std::path::Path,

	Environment:&BBTreeMap<String, String>,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<Vec<String>> {

	::MountainComposition::Tauri::Clear_Resource_Destination::Report(
		LandRoot, true,
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn(
		LandRoot,

		Environment,

		true,
	)?;

	let Icons =
		crate::Build::Driver::CLI::Stage::Icon::Fn(LandRoot, Environment)?;

	let Override = crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn(
		Environment,

		Icons.as_ref(),
	)
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	Ok(vec!["--config".to_string(), Override])
}

use bbtree::unsync::BBTreeMap;
