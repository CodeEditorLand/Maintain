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

use crate::Build::Driver::{
	Export::{
		Bundle::{
			Tier::Fn as Tier,
		},
		Contract::Context::ContractContextRowType as Context,
		Hook::{
			Stage::Fn as Stage,
		},
		Store::{
			Absent::Fn as Absent,
		},
	},
	Procedure::{
		Outcome::ProcedureOutcomeRow as Outcome,
	},
};

use self::Fn as Build;
