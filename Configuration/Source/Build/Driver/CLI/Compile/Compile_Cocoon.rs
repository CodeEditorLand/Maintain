//! # Build::Driver::CLI::Compile::Compile_Cocoon: build Cocoon's bootstrap bundle when the route spawns the Cocoon extension host

/// Build Cocoon's bootstrap bundle when the route spawns the Cocoon extension
/// host (`ExtensionHost` is `CocoonNode` or `CocoonInProcess`), so a fresh
/// build produces
/// `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` before Tauri
/// packages the `Cocoon/` resources.
pub(crate) fn Fn(
	Root: &std::path::Path,

	Environment: &BBTreeMap<String, String>,

	Release: bool,
) -> ErrorResultType<()> {
	let Preset_Name = Environment
		.get("LandPreset")
		.cloned()
		.filter(|Each| !Each.trim().is_empty())
		.unwrap_or_else(|| {
			String::from(Common::Domain::Route::Environment::Default)
		});

	if !matches!(
		crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
			Root,
			&Preset_Name
		)?
		.ok_or_else(|| {
			RuntimeErrorEnum::Refused(format!(
				"cocoon: no route preset `{Preset_Name}` for the extension host"
			))
		})?
		.ExtensionHost
		.as_str(),
		"CocoonNode" | "CocoonInProcess"
	) {
		return Ok(());
	}

	let CocoonDirectory = Root.join("Element/Cocoon");

	let Script = CocoonDirectory.join("Source/prepublishOnly.sh");

	if !Script.is_file() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"cocoon: missing {}",
			Script.display()
		)));
	}

	// Build the child `PATH` with the host separator (`std::env::join_paths`)
	// and prepend the resolved POSIX shell's directory, so a plain
	// cmd/PowerShell host without Git for Windows on `PATH` can still run the
	// script and the package scripts it starts.
	let CocoonPath = ::Runtime::Shell::Environment::Path::Fn(&[
		CocoonDirectory.join("node_modules").join(".bin"),
		Root.join("node_modules").join(".bin"),
	]);

	// The script and the package scripts it starts use `Rest` (through
	// `RestBinary` or `../../Target/debug/Rest`); pass the host-suffixed
	// resolved binary so Windows does not need a bare `Rest` on `PATH`.
	let RestBinary = match Environment.get("RestBinary") {
		Some(Value) => Value.clone(),

		None => {
			Spatial::Path::Slash::Fn(&Constructive::Requirement::Binary::Fn(
				"Rest", Root, Release,
			))
		},
	};

	let mut Extra: Vec<(String, String)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	Extra.push((String::from("RestBinary"), RestBinary));

	Extra.push((String::from("PATH"), CocoonPath));

	let Specification = Hosted::Process::Specification::Specification::New(
		::Runtime::Shell::Resolve::Program::Fn(),
	)
	.With_Arguments(["Source/prepublishOnly.sh"])
	.With_WorkingDirectory(CocoonDirectory.clone())
	.With_Environment(Extra)
	.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
	.With_Stdout(Hosted::Process::Output::Output::Inherit)
	.With_Stderr(Hosted::Process::Output::Output::Inherit);

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Cause| {
			RuntimeErrorEnum::Command(format!("cocoon prepublishOnly: {Cause}"))
		})?;

	if !Outcome.Success {
		return Err(RuntimeErrorEnum::Refused(format!(
			"cocoon prepublishOnly failed: exit code {:?}",
			Outcome.ExitCode
		)));
	}

	Ok(())
}

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::Driver::CLI::Resolve::Build::Fn as Build;
use self::Fn as Compile_Cocoon;
