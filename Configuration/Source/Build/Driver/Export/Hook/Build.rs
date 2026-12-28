//! # Build::Driver::Export::Hook::Build: The `build` hook: run the legacy build through `Build::Driver::CLI::Stage::Execute::Fn`

/// The `build` hook: run the legacy build through
/// `Build::Driver::CLI::Stage::Execute::Fn` with the profile environment and
/// the build arguments, and digest the build over the profile and `NODE_ENV`.
///
/// The web dispersion (`web-browser`) has no Tauri build: its product is the
/// server tree `compile`/`stage` already produced, so the hook resolves the
/// `Rest/Tree` junction instead of calling `Execute`.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	if Context.Profile == "web-browser" {
		let Variant = Context
			.Environment
			.get("Product")
			.map(|Value| Value.as_str())
			.unwrap_or("");

		// R17: no store, no junction to resolve.
		if Absent(&Context.Knowledge) {
			println!(
				"note: build store absent; Rest/Tree junction not checked"
			);

			return Ok(Outcome {
				Command:String::from("Rest server (web dispersion)"),

				Digest:Projective::File::Digest_Of::Fn(&format!(
					"build|web|store-absent|{Variant}"
				)),

				Gate:String::from("store absent (R17): junction not checked"),

				Receipt:String::new(),
			});
		}

		let Digest = crate::Build::Driver::CLI::Producer::Require_Closed::Fn(
			&Context.Knowledge,

			Variant,

			"compile",
		)?;

		return Ok(Outcome {
			Command:String::from("Rest server (web dispersion)"),

			Digest,

			Gate:String::from("Rest/Tree closed"),

			Receipt:String::new(),
		});
	}

	crate::Build::Driver::CLI::Stage::Execute::Fn(
		&Context.Profile,

		&Context.Config,

		&Context.Environment,

		&Context.BuildArgs,
	)
	.map_err(|Cause| Cause.to_string())?;

	let Tier = match crate::Build::Resolution::Profile_Descriptor::Is_Release(
		&Context.Profile,

		&Context.Environment,
	) {
		true => "release",

		false => "debug",
	};

	Ok(Outcome {
		Command:String::from("Execute"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"build|{}|{}",

			Context.Profile, Tier
		)),

		Gate:String::from("build exit 0"),

		Receipt:String::new(),
	})
}

use std::{collections::HashMap, path::PathBuf};

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Bundle_Path::Fn as Bundle_Path,
			Distribution_Configured::Fn as Distribution_Configured,
			Find_App::Fn as Find_App,
			Find_Files::Fn as Find_Files,
			NonEmpty::Fn as NonEmpty,
			Tier::Fn as Tier,
		},
		Contract::Context::Struct as Context,
		Distribution::{
			Updater_Manifest::Fn as Updater_Manifest,
			Verify_Command::Fn as Verify_Command,
			Verify_Distribution::Fn as Verify_Distribution,
		},
		Hook::{
			Compile::Fn as Compile,
			Derive::Fn as Derive,
			Package::Fn as Package,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Stage::Fn as Stage,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Store::{
			Absent::Fn as Absent,
			Locked::Fn as Locked,
			Refresh_Derived::Fn as Refresh_Derived,
			Refresh_Store::Fn as Refresh_Store,
			Retry::Fn as Retry,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Build;
