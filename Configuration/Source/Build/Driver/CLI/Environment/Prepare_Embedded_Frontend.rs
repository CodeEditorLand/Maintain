//! # Build::Driver::CLI::Environment::Prepare_Embedded_Frontend: build the Sky pages and materialize the embedded frontend before Tauri validates `frontendDist` (`Target/frontend`)

/// Build the Sky pages and materialize the embedded frontend before Tauri
/// validates `frontendDist` (`Target/frontend`). `Maintain Run`'s Tauri dev
/// path calls this before `pnpm tauri dev`; `Maintain Build` performs the same
/// steps with its full child environment.
pub(crate) fn Fn(
	LandRoot: &std::path::Path,

	Environment: &BBTreeMap<String, String>,

	IsDebug: bool,
) -> ErrorResultType<()> {
	let MaintainBinary =
		Constructive::Requirement::Binary::Fn("Maintain", LandRoot, !IsDebug);

	let StoreBinary =
		Constructive::Requirement::Binary::Fn("Store", LandRoot, !IsDebug);

	let RestBinary =
		Constructive::Requirement::Binary::Fn("Rest", LandRoot, !IsDebug);

	let mut Pairs: Vec<(&str, &str)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Pairs.push(("MaintainBinary", MaintainBinary.as_str()));

	Pairs.push(("StoreBinary", StoreBinary.as_str()));

	Pairs.push(("RestBinary", RestBinary.as_str()));

	Pairs.push(("MAINTAIN_CLI_MERGED", "true"));

	// With `LAND_REACTOR_BUILD=1`, the frontend cache skips the Sky pages build
	// and the materialization when the fingerprint and the recorded outputs
	// still match, and repairs only the materialization when the Sky pages are
	// intact. With the env unset this runs the unchanged stage directly.
	crate::Build::Transaction::Frontend::Run::Fn(
		LandRoot,
		Environment,
		Some(std::path::Path::new(&MaintainBinary)),
		|| {
			println!("\nPreparing Sky pages and embedded frontend...");

			let SkyArgs = [
				"run",
				"prepublishOnly",
				"--filter=@codeeditorland/sky",
				"--force",
			];

			let SkyCode = Stream::Fn("pnpm", &SkyArgs, LandRoot, &Pairs)
				.map_err(|Cause| {
					RuntimeErrorEnum::Command(format!(
						"Failed to build Sky pages: {Cause}"
					))
				})?;

			if SkyCode != 0 {
				return Err(RuntimeErrorEnum::Command(format!(
					"Sky pages build failed with exit code: {SkyCode}"
				)));
			}

			::MountainComposition::Pipeline::Prepare_Frontend::Fn(LandRoot)
				.map_err(|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"frontend preparation: {Cause}"
					))
				})
		},
		|| {
			::MountainComposition::Pipeline::Prepare_Frontend::Fn(LandRoot)
				.map_err(|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"frontend preparation: {Cause}"
					))
				})
		},
	)
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command::Stream;

use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use self::Fn as Prepare_Embedded_Frontend;
