//! # Build::Transaction::Mountain: Mountain's build composition, owned by Maintain
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, IsDev:bool) -> Result<(), String>`: run Mountain's ordered
//!   build pipeline from `Root`, emit generated tables into
//!   `Root/Configuration/Generated/Rest`
//!   (`Common::Surface::Path::Roots::RestGeneratedRoot::Const`), and return the outcome.
//! - `Generated() -> PathBuf`: `Configuration/Generated/Rest` under the
//!   Mountain root.
//! - `Out(<File>, <Text>)`: write one generated file through `Eliminate::Stage::Emit`
//!   (provenance + write-if-changed).
//! - `Require_Fact(<At>, <What>, <File>) -> Result<(), String>`: refuse a
//!   missing required fact file, naming it and the generated file it would
//!   derive (shared by every Rest-fact emitter).
//! - `MUST` restore the process working directory after running (mechanism:
//!   saved cwd + restore on every exit path).
//!
//! ## Limits
//!
//! - Does not call `tauri_build::build()`; the Mountain build script keeps that
//!   call (Tauri's own build hook) after this composition returns.
//! - Does not resolve the environment or write Tauri config; the child modules
//!   own those.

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

pub mod Fact;
pub mod Model;
pub mod Registry;
pub mod Tauri;
pub mod Config;
pub mod Pipeline;

use std::path::Path;

use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;

#[cfg(test)]
mod Tests {
	#[test]
	fn RegenerateMountainGenerated() {
		let Root =
			std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

		let Mountain = Root.join("Element/Mountain");

		std::fs::create_dir_all(
			Mountain.join("Configuration/Generated/Rest"),
		)
		.expect("rest dir");

		let Out = Root.join("Target/MountainOut");

		std::fs::create_dir_all(&Out).expect("out dir");

		unsafe {
			std::env::set_var("OUT_DIR", &Out);

			std::env::set_var("CARGO_MANIFEST_DIR", Mountain.display().to_string());

			std::env::set_var("LAND_STORE_LEGACY", "1");

			std::env::set_var("DEBUG", "true");

			std::env::set_var("TARGET", "x86_64-pc-windows-msvc");

			std::env::set_var("HOST", "x86_64-pc-windows-msvc");

			std::env::set_var("PROFILE", "debug");

			std::env::set_var("OPT_LEVEL", "0");

			std::env::set_var("CARGO_CFG_PANIC", "abort");

			std::env::set_var("CARGO_CFG_TARGET_FEATURE", "");
		}

		super::Fn(&Mountain, false).expect("mountain transaction");
	}
}
